use crate::{
    actions,
    model::{
        memory::{PRIVATE_CHANGE, RAM_CHANGE},
        Identity, Key, Mode, Snapshot, View,
    },
    workers::*,
};
use std::{
    cell::RefCell,
    mem::size_of,
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::Gdi::*,
        System::{LibraryLoader::GetModuleHandleW, RemoteDesktop::*},
        UI::{Controls::*, HiDpi::*, Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
    },
};
mod app_history;
mod catalog;
mod columns;
use columns::{Columns, HEADINGS};
mod exits;
mod export;
mod family;
mod files;
mod focus;
mod icons;
mod image_info;
mod launch;
mod menu;
mod navigation;
mod network;
mod paint;
mod panel;
mod performance;
mod refresh;
mod session;
mod spikes;
mod theme;
mod threads;
mod tray;
mod tree;
mod users;
mod window_list;
use theme::Palette;
const OVERVIEW: i32 = 62;
const TABLE_Y: i32 = 114;
const STATUS: i32 = 36;
const INSPECTOR: i32 = 146;
const SEARCH_LEFT: i32 = 282;
const SEARCH_RIGHT: i32 = 226;
// Static labels immediately preceding native controls provide their names
// to Windows accessibility clients without adding visible text or tab stops.
const LABEL_BASE: usize = 5000;
unsafe fn control_label(parent: HWND, id: usize, title: *const u16) {
    let label = (LABEL_BASE + id) as i32;
    let h = GetDlgItem(parent, label);
    if h.is_null() {
        CreateWindowExW(
            0,
            w!("STATIC"),
            title,
            WS_CHILD,
            0,
            0,
            0,
            0,
            parent,
            label as HMENU,
            GetModuleHandleW(null()),
            null(),
        );
    } else {
        SetWindowTextW(h, title);
    }
}
const SEARCH: usize = 10;
const TABLE: usize = 11;
const OPTIONS: usize = 12;
const ACTIONS: usize = 13;
const DETAILS: usize = 14;
const MANAGE_WINDOWS: usize = 15;
const CLOSE_WINDOW: usize = 118;
const CLEAR_OWNER: usize = 119;
const RUN_TASK: usize = 120;
const END: usize = 16;
const COPY: usize = 17;
const PATH: usize = 18;
const RATE: usize = 19;
const REFRESH_NOW: usize = 121;
const ALERTS: usize = 122;
const FILE_DETAILS: usize = 123;
const FILE_SECURITY: usize = 124;
const COPY_HASH: usize = 125;
const END_TREE: usize = 126;
const EXPORT: usize = 127;
const FAMILY: usize = 128;
const MINIMIZE_TRAY: usize = 129;
const MEMORY_VIEW: usize = 2110;
const GROUP_CORES: usize = 2111;
const EXPAND_CPU: usize = 2112;
const WATCH_PINS: usize = 2113;
const RATES: [&str; 5] = [
    "Auto refresh",
    "Every 1 s",
    "Every 5 s",
    "Manual · F5",
    "Pause list",
];
const LIST: usize = 20;
const TREE: usize = 21;
const APPS: usize = 22;
const CLEAR: usize = 23;
const LOCATION: usize = 24;
const BACK: usize = 33;
const WATCH: usize = 34;
const MONITOR: usize = 35;
const FILTERS: usize = 36;
const SHOW_TREE: usize = 37;
const PARENT: usize = 38;
const RECENT: usize = 39;
const CLEAR_EXITS: usize = 46;
const PROCESSORS: usize = 47;
const KERNEL: usize = 48;
const SPIKES: usize = 49;
const CLEAR_SPIKES: usize = 50;
const FILE_PICK: usize = 51;
const FILE_REFRESH: usize = 52;
const NETWORK: usize = 71;
const NET_HOLD: usize = 72;
const NET_REFRESH: usize = 73;
const NET_COPY: usize = 74;
const STARTUP_APPS: usize = 75;
const SERVICES: usize = 76;
const CAT_SETTINGS: usize = 77;
const CAT_REFRESH: usize = 78;
const CAT_HOLD: usize = 79;
const CAT_COPY: usize = 80;
const CAT_SHOW: usize = 81;
const HOSTED_SERVICES: usize = 82;
const GPU: usize = 83;
const SCHEDULING: usize = 84;
const PERF_REFRESH: usize = 85;
const GPU_HOLD: usize = 86;
const PROCESS_GPU: usize = 87;
const SUSPEND: usize = 88;
const RESUME: usize = 89;
const RESUME_ALL: usize = 90;
const IMAGE_INFO: usize = 91;
const TRAFFIC: usize = 92;
const COMMAND_LINE: usize = 93;
const COMMAND_TEXT: usize = 94;
const USERS: usize = 95;
const APP_HISTORY: usize = 96;
const HIST_RESET: usize = 97;
const HIST_STOP: usize = 98;
const HIST_OPEN: usize = 115;
const WINDOWS: usize = 116;
const SWITCH_WINDOW: usize = 117;
const NAV: usize = 99;
const NAV_FIRST: usize = 100;
const PINNED: usize = NAV_FIRST + 2;
const PIN: usize = 114;
const NAV_LAST: usize = 112;
const THREADS: usize = 113;
const CONTROL_COUNT: usize = FILTERS + 1 - SEARCH + THREADS + 1 - NAV;
type ControlBounds = [Option<(i32, i32, i32, i32)>; CONTROL_COUNT];
fn slot(id: usize) -> usize {
    if id >= NAV {
        FILTERS + 1 - SEARCH + id - NAV
    } else {
        id - SEARCH
    }
}
const COPY_PID: usize = 25;
const EXPAND: usize = 26;
const FREEZE: usize = 27;
const TOP: usize = 28;
const SYSTEM_THEME: usize = 29;
const LIGHT_THEME: usize = 30;
const DARK_THEME: usize = 31;
const THEME: usize = 32;
const SYNC: u32 = WM_APP + 3;
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(Some(0)).collect()
}
unsafe fn text(h: HWND) -> String {
    let mut buf = vec![0u16; GetWindowTextLengthW(h) as usize + 1];
    let n = GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32);
    String::from_utf16_lossy(&buf[..n as usize])
}
unsafe fn send(h: HWND, m: u32, w: usize, l: isize) -> isize {
    SendMessageW(h, m, w, l)
}
fn ptr<T>(v: &mut T) -> isize {
    v as *mut _ as isize
}
thread_local! {static APP:RefCell<Option<App>>=const{RefCell::new(None)};}
enum Update {
    Sample(Snapshot, Option<paint::MemoryFrame>),
    Filter,
    FileResults,
    Sort,
    Freeze,
    Mode(Mode, Option<Key>),
    Toggle(usize),
}
struct App {
    h: HWND,
    list: HWND,
    edit: HWND,
    controls: [HWND; CONTROL_COUNT],
    tips: HWND,
    theme: Palette,
    override_dark: Option<bool>,
    active_menu: Option<menu::Appearance>,
    overview: Option<paint::Surface>,
    tray_enabled: bool,
    tray: Option<tray::Meter>,
    watch: Option<focus::Monitor>,
    watch_token: u64,
    icons: icons::Icons,
    columns: [RECT; columns::COUNT],
    live_columns: Columns,
    dpi: i32,
    fonts: [HFONT; 5],
    nav_collapsed: bool,
    images: HIMAGELIST,
    view: View,
    exits: crate::model::exits::ExitLog,
    review: Option<exits::Review>,
    app_log: Option<Box<crate::model::apps::Log>>,
    spikes: crate::model::spikes::Log,
    panel: Option<panel::Panel>,
    workers: Workers,
    selected: Option<Key>,
    highlighted: Option<usize>,
    expanded: bool,
    details_key: Option<std::sync::Arc<Key>>,
    file_summary: String,
    lookup_pending: bool,
    has_path: bool,
    busy: bool,
    export: Option<export::Job>,
    suspensions: Vec<actions::suspension::Suspension>,
    session: session::Session,
    resumed_at: Option<Instant>,
    paused: bool,
    active_window: bool,
    pace: Pace,
    resume_rate: usize,
    manual_expired: bool,
    auto_seconds: u64,
    last_input: Option<Instant>,
    error: bool,
    notice: Option<(String, Instant)>,
    history: Vec<GraphPoint>,
    preview_free: Option<u64>,
    width: i32,
    height: i32,
}
impl App {
    unsafe fn new(h: HWND, workers: Workers) -> Self {
        workers.attach(h);
        let mut client = RECT::default();
        GetClientRect(h, &mut client);
        let mut a = Self {
            h,
            edit: null_mut(),
            list: null_mut(),
            controls: [null_mut(); CONTROL_COUNT],
            tips: null_mut(),
            theme: theme::preference(None),
            override_dark: None,
            active_menu: None,
            overview: None,
            tray_enabled: false,
            tray: None,
            watch: None,
            watch_token: 0,
            icons: icons::Icons::new(h),
            columns: [RECT::default(); columns::COUNT],
            live_columns: Columns::default(),
            dpi: (GetDpiForWindow(h) as i32).max(96),
            fonts: [null_mut(); 5],
            nav_collapsed: false,
            images: 0,
            view: View::default(),
            exits: Default::default(),
            review: None,
            app_log: None,
            spikes: Default::default(),
            panel: None,
            workers,
            selected: None,
            highlighted: None,
            expanded: false,
            details_key: None,
            file_summary: String::new(),
            lookup_pending: false,
            has_path: false,
            busy: false,
            export: None,
            suspensions: Vec::new(),
            session: Default::default(),
            resumed_at: None,
            paused: false,
            active_window: true,
            pace: Pace::Auto,
            resume_rate: 0,
            manual_expired: false,
            auto_seconds: 1,
            last_input: None,
            error: false,
            notice: None,
            history: vec![],
            preview_free: None,
            width: client.right,
            height: client.bottom,
        };
        // Use the resize layout for the first frame too. Creating zero-sized
        // controls and moving them later repeats native size and layout work.
        let positions = a.control_bounds();
        let instance = GetModuleHandleW(null());
        checkpoint!("bounds");
        for (id, class, title, style) in [
            (
                FILTERS,
                w!("BUTTON"),
                "Filters",
                (BS_CHECKBOX | BS_PUSHLIKE) as u32,
            ),
            (SEARCH, w!("EDIT"), "", ES_AUTOHSCROLL as u32),
            (
                TABLE,
                WC_LISTVIEWW,
                "Processes",
                LVS_OWNERDATA
                    | LVS_REPORT
                    | LVS_SINGLESEL
                    | LVS_SHOWSELALWAYS
                    | LVS_SHAREIMAGELISTS,
            ),
            (BACK, w!("BUTTON"), "&Processes", 0),
            (CLEAR, w!("BUTTON"), "Clear", 0),
            (OPTIONS, w!("BUTTON"), "&More", 0),
            (
                RATE,
                w!("COMBOBOX"),
                "",
                CBS_DROPDOWNLIST as u32 | WS_VSCROLL,
            ),
            (
                LIST,
                w!("BUTTON"),
                "&List",
                (BS_CHECKBOX | BS_PUSHLIKE) as u32,
            ),
            (
                TREE,
                w!("BUTTON"),
                "T&ree",
                (BS_CHECKBOX | BS_PUSHLIKE) as u32,
            ),
            (
                APPS,
                w!("BUTTON"),
                "&Apps",
                (BS_CHECKBOX | BS_PUSHLIKE) as u32,
            ),
            (NAV, w!("BUTTON"), "Menu", 0),
        ]
        .into_iter()
        .chain(
            navigation::ITEMS
                .iter()
                .enumerate()
                .map(|(i, (label, _, _))| {
                    (
                        NAV_FIRST + i,
                        w!("BUTTON"),
                        // The custom painter uses ITEMS directly. Windows
                        // treats a single ampersand as a mnemonic marker.
                        if *label == "Disk & network" {
                            "Disk && network"
                        } else {
                            *label
                        },
                        BS_PUSHLIKE as u32 | BS_CHECKBOX as u32,
                    )
                }),
        ) {
            #[cfg(feature = "startup-trace")]
            if id == NAV {
                checkpoint!("nav_start");
            }
            match id {
                SEARCH => control_label(h, id, w!("Search name, PID or filter   ·   Ctrl+F")),
                TABLE => control_label(h, id, w!("Processes")),
                RATE => control_label(h, id, w!("Refresh interval")),
                _ => {}
            }
            let (x, y, width, height) = positions[slot(id)].unwrap_or_default();
            let child = CreateWindowExW(
                0,
                class,
                wide(title).as_ptr(),
                WS_CHILD
                    | WS_TABSTOP
                    | WS_CLIPSIBLINGS
                    | style
                    | if matches!(id, BACK | CLEAR) {
                        0
                    } else {
                        WS_VISIBLE
                    },
                x,
                y,
                width,
                height,
                h,
                id as HMENU,
                instance,
                null(),
            );
            assert!(!child.is_null(), "Cannot create control {id}");
            a.controls[slot(id)] = child;
            #[cfg(feature = "startup-trace")]
            match id {
                SEARCH => checkpoint!("search"),
                TABLE => checkpoint!("table"),
                RATE => checkpoint!("rate"),
                _ => (),
            }
        }
        checkpoint!("nav_ready");
        send(a.c(LIST), BM_SETCHECK, 1, 0);
        send(a.c(NAV_FIRST), BM_SETCHECK, 1, 0);
        let rate = a.c(RATE);
        for label in RATES {
            send(rate, CB_ADDSTRING, 0, wide(label).as_ptr() as isize);
        }
        send(rate, CB_SETCURSEL, 0, 0);
        let edit = a.c(SEARCH);
        let list = a.c(TABLE);
        a.edit = edit;
        a.list = list;
        send(
            edit,
            EM_SETCUEBANNER,
            1,
            w!("Search name, PID or filter   ·   Ctrl+F") as isize,
        );
        send(edit, EM_SETLIMITTEXT, 512, 0);
        // Batch header, font, row-height and theme changes before the first show.
        send(list, WM_SETREDRAW, 0, 0);
        send(
            list,
            LVM_SETEXTENDEDLISTVIEWSTYLE,
            0,
            (LVS_EX_FULLROWSELECT | LVS_EX_DOUBLEBUFFER | LVS_EX_LABELTIP | LVS_EX_HEADERDRAGDROP)
                as isize,
        );
        let widths = a.column_widths();
        for (i, id) in a.live_columns.iter().enumerate() {
            let mut label = wide(HEADINGS[id]);
            let mut col = LVCOLUMNW {
                mask: LVCF_TEXT | LVCF_FMT | LVCF_WIDTH,
                fmt: if i == 0 { LVCFMT_LEFT } else { LVCFMT_RIGHT },
                pszText: label.as_mut_ptr(),
                cx: widths[id],
                ..Default::default()
            };
            send(list, LVM_INSERTCOLUMNW, i, ptr(&mut col));
        }
        checkpoint!("columns");
        a.scale(a.dpi);
        // The native combo computes its closed height from the font and
        // CB_SETITEMHEIGHT. Reapply just its bounds once those are known.
        if let Some((x, y, w, h)) = positions[slot(RATE)] {
            SetWindowPos(
                rate,
                null_mut(),
                x,
                y,
                w,
                h,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW,
            );
        }
        checkpoint!("scale");
        a.install_visuals();
        checkpoint!("visuals");
        a.arrow();
        send(list, WM_SETREDRAW, 1, 0);
        a
    }
    fn c(&self, id: usize) -> HWND {
        self.controls[slot(id)]
    }
    fn px(&self, n: i32) -> i32 {
        (n * self.dpi + 48) / 96
    }
    unsafe fn scale(&mut self, dpi: i32) {
        self.dpi = dpi.max(96);
        let old = self.fonts;
        for (i, (height, weight)) in [(14, 400), (24, 600), (13, 600), (17, 600), (17, 400)]
            .into_iter()
            .enumerate()
        {
            self.fonts[i] = CreateFontW(
                -self.px(height),
                0,
                0,
                0,
                weight,
                0,
                0,
                0,
                DEFAULT_CHARSET as u32,
                0,
                0,
                CLEARTYPE_QUALITY as u32,
                0,
                if i == 4 {
                    w!("Segoe Fluent Icons")
                } else {
                    w!("Segoe UI")
                },
            );
        }
        self.update_control_style();
        for (index, h) in self.controls.into_iter().enumerate() {
            // Navigation is painted with the current DPI fonts from STYLE,
            // including in high contrast. Native button fonts are unused.
            if !h.is_null() && !(slot(NAV)..=slot(NAV_LAST)).contains(&index) {
                send(h, WM_SETFONT, self.fonts[0] as usize, 0);
            }
        }
        self.layout_command();
        for f in old {
            if !f.is_null() {
                DeleteObject(f);
            }
        }
        send(
            self.c(RATE),
            CB_SETITEMHEIGHT,
            usize::MAX,
            self.px(22) as isize,
        );
        let old = self.images;
        self.images = ImageList_Create(1, self.px(28), ILC_COLOR32, 1, 1);
        send(
            self.list,
            LVM_SETIMAGELIST,
            LVSIL_SMALL as usize,
            self.images,
        );
        if old != 0 {
            ImageList_Destroy(old);
        }
    }
    fn action_bounds(&self, id: usize) -> (i32, i32, i32, i32) {
        let (offset, width) = if id == ACTIONS { (111, 95) } else { (264, 147) };
        (
            self.width - self.px(offset),
            self.height - self.px(33),
            self.px(width),
            self.px(29),
        )
    }
    // A List session with no selection needs none of these native windows.
    // Create them hidden and reuse them across selection and page changes.
    unsafe fn ensure_footer_control(&mut self, id: usize) -> bool {
        if !self.c(id).is_null() {
            return true;
        }
        let title = match id {
            ACTIONS => w!("Act&ions"),
            THREADS => w!("Inspect threads"),
            DETAILS => w!("&Hide"),
            COPY => w!("Copy &path"),
            LOCATION => w!("Open &location"),
            PATH => w!(""),
            _ => unreachable!(),
        };
        let (class, style) = if id == PATH {
            control_label(self.h, id, w!("Executable path"));
            (w!("EDIT"), (ES_READONLY | ES_AUTOHSCROLL) as u32)
        } else {
            (w!("BUTTON"), 0)
        };
        let (x, y, w, h) = if matches!(id, ACTIONS | THREADS) {
            self.action_bounds(id)
        } else {
            (0, 0, 0, 0)
        };
        let child = CreateWindowExW(
            0,
            class,
            title,
            WS_CHILD | WS_TABSTOP | WS_CLIPSIBLINGS | style,
            x,
            y,
            w,
            h,
            self.h,
            id as HMENU,
            GetModuleHandleW(null()),
            null(),
        );
        if child.is_null() {
            self.note("Windows could not create the process controls.");
            return false;
        }
        self.controls[slot(id)] = child;
        send(child, WM_SETFONT, self.fonts[0] as usize, 0);
        self.style_footer(id);
        true
    }
    fn footer_height(&self) -> i32 {
        self.px(STATUS + if self.expanded { INSPECTOR } else { 0 })
    }
    fn search_box(&self) -> RECT {
        if self.catalog().is_some() || self.app_history().is_some() || self.windows().is_some() {
            return RECT {
                left: self.px(190),
                top: self.px(59),
                right: self.page_width()
                    - self.px(if self.windows().is_some() { 135 } else { 245 }),
                bottom: self.px(95),
            };
        }
        RECT {
            left: self.nav_width() + self.px(SEARCH_LEFT),
            top: self.px(65),
            right: self.width - self.px(SEARCH_RIGHT),
            bottom: self.px(101),
        }
    }
    fn control_bounds(&self) -> ControlBounds {
        let (w, h) = (self.width, self.height);
        let panel = self.watch.is_some() || self.panel.is_some();
        let p = |x| self.px(x);
        // Move siblings in a single transaction. A synchronous MoveWindow
        // repaint can run halfway through layout and copy stale pixels.
        let mut positions = [None; CONTROL_COUNT];
        let mut place = |id: usize, x: i32, y: i32, width: i32, height: i32| {
            positions[slot(id)] = Some((x, y, width.max(1), height.max(1)));
        };
        let side = self.nav_width();
        place(NAV, side - p(48), p(13), p(40), p(38));
        if side > 0 {
            for id in NAV_FIRST..=NAV_LAST {
                let (top, height) = self.nav_row(id);
                place(id, p(9), top, side - p(18), height);
            }
        }
        if !panel {
            for (i, id) in [LIST, TREE, APPS].into_iter().enumerate() {
                // Round shared edges once. At 125% a separately rounded
                // width overlaps the next tab by a physical pixel.
                let start = 16 + i as i32 * 82;
                let left = p(start);
                place(id, side + left, p(64), p(start + 82) - left, p(38));
            }

            let field = self.search_box();
            let clear_width = if self.theme.contrast { p(50) } else { p(30) };
            let filter_width = if self.theme.contrast { p(54) } else { p(30) };
            place(FILTERS, field.left + p(4), p(69), filter_width, p(28));
            let edit_x = field.left + filter_width + p(6);
            place(
                SEARCH,
                edit_x,
                p(73),
                field.right - edit_x - clear_width - p(6),
                p(22),
            );
            place(
                CLEAR,
                field.right - clear_width - p(4),
                p(69),
                clear_width,
                p(28),
            );
            place(RATE, w - p(216), p(69), p(144), p(182));
            place(OPTIONS, w - p(66), p(66), p(50), p(34));
            let bottom = h - self.footer_height();
            place(
                TABLE,
                side + p(16),
                p(TABLE_Y),
                w - side - p(32),
                bottom - p(TABLE_Y),
            );
            for id in [ACTIONS, THREADS] {
                if !self.c(id).is_null() {
                    let (x, y, cx, cy) = self.action_bounds(id);
                    place(id, x, y, cx, cy);
                }
            }
            if self.expanded {
                place(DETAILS, w - p(66), bottom + p(5), p(50), p(30));
                place(
                    PATH,
                    side + p(24),
                    bottom + p(113),
                    w - side - p(302),
                    p(23),
                );
                place(COPY, w - p(263), bottom + p(107), p(104), p(31));
                place(LOCATION, w - p(150), bottom + p(107), p(132), p(31));
            }
        }
        positions
    }
    unsafe fn layout(&mut self) {
        self.overview = None;
        let mut rect = RECT::default();
        GetClientRect(self.h, &mut rect);
        self.width = rect.right;
        self.height = rect.bottom;
        let panel = self.watch.is_some() || self.panel.is_some();
        let positions = self.control_bounds();
        let flags = SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOREDRAW | SWP_NOCOPYBITS;
        let mut batch = BeginDeferWindowPos(self.controls.len() as i32);
        for (hwnd, pos) in self.controls.into_iter().zip(positions) {
            if batch.is_null() {
                break;
            }
            if let Some((x, y, cx, cy)) = pos {
                batch = DeferWindowPos(batch, hwnd, null_mut(), x, y, cx, cy, flags);
            }
        }
        if batch.is_null() || EndDeferWindowPos(batch) == 0 {
            for (hwnd, pos) in self.controls.into_iter().zip(positions) {
                if let Some((x, y, cx, cy)) = pos {
                    SetWindowPos(hwnd, null_mut(), x, y, cx, cy, flags);
                }
            }
        }
        self.nav_visibility();
        if panel {
            self.layout_watch();
            self.layout_command();
            if self.catalog().is_some() || self.app_history().is_some() || self.windows().is_some()
            {
                self.layout_panel_search();
            }
        } else {
            self.size_columns();
            for id in [DETAILS, COPY, PATH, LOCATION] {
                if !self.c(id).is_null() {
                    ShowWindow(self.c(id), if self.expanded { SW_SHOWNA } else { SW_HIDE });
                }
            }
        }
        // Queue a complete pass after the layout borrow ends, including the
        // combo, buttons, native edits, list and its header.
        RedrawWindow(
            self.h,
            null(),
            null_mut(),
            RDW_INVALIDATE | RDW_ERASE | RDW_ALLCHILDREN,
        );
    }
    unsafe fn arrow(&self) {
        self.update_control_style();
        let head = send(self.list, LVM_GETHEADER, 0, 0) as HWND;
        for (i, id) in self.table_columns().iter().enumerate() {
            let mut col = HDITEMW {
                mask: HDI_FORMAT,
                ..Default::default()
            };
            send(head, HDM_GETITEMW, i, ptr(&mut col));
            let original = col.fmt;
            col.fmt &= !(HDF_SORTDOWN | HDF_SORTUP);
            let (sort, desc) = self.table_sort();
            if id == sort {
                col.fmt |= if desc { HDF_SORTDOWN } else { HDF_SORTUP };
            }
            if col.fmt != original {
                send(head, HDM_SETITEMW, i, ptr(&mut col));
            }
        }
    }
    // Only the live table can resolve a selection to an actionable process.
    unsafe fn selected_position(&self) -> Option<usize> {
        if self.review.is_some() || self.panel.is_some() {
            return None;
        }
        self.table_position()
    }
    unsafe fn table_position(&self) -> Option<usize> {
        let index = send(
            self.list,
            LVM_GETNEXTITEM,
            usize::MAX,
            LVNI_SELECTED as isize,
        );
        usize::try_from(index)
            .ok()
            .filter(|&i| i < self.table_len())
    }
    unsafe fn active(&self) -> Option<Key> {
        self.view.row(self.selected_position()?).map(|r| r.key)
    }
    unsafe fn selected_id(&self) -> Option<Identity> {
        self.view.identity(self.selected_position()?)
    }
    unsafe fn select(&self, i: Option<usize>) {
        let mut item = LVITEMW {
            stateMask: LVIS_SELECTED | LVIS_FOCUSED,
            ..Default::default()
        };
        send(self.list, LVM_SETITEMSTATE, usize::MAX, ptr(&mut item));
        if let Some(index) = i {
            item.state = item.stateMask;
            send(self.list, LVM_SETITEMSTATE, index, ptr(&mut item));
        }
    }
    unsafe fn install_sample(&mut self, mut s: Snapshot) -> bool {
        let pins = self.view.pin_count();
        self.view.apply_pins(&mut s.rows);
        if pins != self.view.pin_count() {
            self.refresh_pin_count();
        }
        if let Some(log) = self.app_log.as_mut() {
            if self.error {
                log.at = None;
            }
            log.observe(&s);
            self.project_history();
        }
        let previous = self.view.snap.as_ref().filter(|_| !self.error);
        let changed = self.exits.observe(previous, &s);
        self.error = false;
        self.history
            .retain(|(at, _, _)| s.at.saturating_duration_since(*at) <= Duration::from_secs(60));
        self.history.push((s.at, s.cpu, memory_percent(s.ram)));
        if self.history.len() > 420 {
            self.history.drain(..self.history.len() - 420);
        }
        if self.panel.is_some() {
            self.update_users(&s);
            self.update_family(&s);
        }
        if let Some(old) = self.view.snap.replace(s) {
            *self.workers.spare.lock().unwrap() = old.rows;
        }
        self.view.update_alerts();
        // The panel has saved the selection and scroll anchor by identity.
        // Leave no stale row indices while it is visible. Frozen order still
        // tracks newly arriving processes at each sample.
        if let Some(panel) = self.panel.as_mut().filter(|_| !self.view.frozen) {
            self.view.order.clear();
            panel.rebuild_on_return = true;
        } else {
            self.view.rebuild();
        }
        changed
    }
    fn searching_files(&self) -> bool {
        self.lookup_pending
            && self.live_table()
            && self.view.filter_kind == crate::model::FilterKind::File
    }
    fn lookup_files(&mut self) {
        if self.lookup_pending || self.paused || !self.live_table() {
            return;
        }
        if let Some((field, keys)) = self.view.file_batch() {
            self.lookup_pending = true;
            self.workers.request(Request::Lookup(field, keys));
        }
    }
    unsafe fn rebuild(&mut self, update: Update) {
        if self.panel.is_some() || self.watch.is_some() {
            if let Update::Sample(s, _) = update {
                self.install_sample(s);
                // These pages repaint on their own worker replies.
                if self.independent_panel() || self.watch.is_some() {
                    return;
                }
                if self
                    .cursor()
                    .is_some_and(|at| self.history.first().is_none_or(|p| at < p.0))
                {
                    self.set_cursor(None);
                }
                InvalidateRect(self.h, null(), 0);
            }
            return;
        }
        if self.review.is_some() {
            let selected = self.exit_key();
            let reset = !matches!(update, Update::Sample(..));
            if let Update::Sample(s, memory) = update {
                let refresh_status = self.error
                    || self
                        .view
                        .snap
                        .as_ref()
                        .is_none_or(|old| old.fallback != s.fallback);
                if !self.install_sample(s) && !refresh_status {
                    let metrics = RECT {
                        left: self.metric_left(),
                        top: 0,
                        right: self.metric_damage_end(memory),
                        bottom: self.px(OVERVIEW),
                    };
                    InvalidateRect(self.h, &metrics, 0);
                    return;
                }
            }
            self.project_exits(selected, reset);
            return;
        }
        let was_searching = self.searching_files();
        let filtering = matches!(update, Update::Filter | Update::FileResults);
        let reset_scroll = matches!(update, Update::Filter | Update::Sort | Update::Mode(..));
        let sample = matches!(update, Update::Sample(..));
        let mut old_memory = None;
        let switching = matches!(update, Update::Mode(..));
        let old = match &update {
            Update::Mode(_, Some(target)) => self.view.process_identity(*target),
            _ => self.selected_id(),
        };
        let top = send(self.list, LVM_GETTOPINDEX, 0, 0) as usize;
        let anchor = self.view.identity(top);
        let count_before = self.view.order.len();
        // The text can change even if the new list is also empty, e.g.
        // an initial filter with no matches after a slow first scan.
        let empty_before = (sample && count_before == 0).then(|| self.empty_table_message());
        let old_badge = self.badge_counts();
        let was_measuring_cpu = self.view.waiting_for_cpu;
        let old_stats = self.selected_stats();
        let visible = send(self.list, LVM_GETCOUNTPERPAGE, 0, 0).max(0) as usize + 2;
        let overview_only = sample && self.history.len() >= 2 && !self.stale() && !self.error;
        let old_fallback = self.view.snap.as_ref().is_some_and(|s| s.fallback);
        let before = if reset_scroll {
            vec![]
        } else {
            (top..(top + visible).min(count_before))
                .map(|i| self.visible_row(i))
                .collect::<Vec<_>>()
        };
        match update {
            Update::Sample(s, memory) => {
                old_memory = memory;
                self.install_sample(s);
            }
            Update::Filter => {
                // Preserve the reset-to-top behavior when the user has scrolled.
                let unchanged = self.view.refilter();
                if unchanged && top == 0 {
                    return;
                }
            }
            Update::FileResults => {
                self.view.refilter();
            }
            Update::Toggle(pos) => self.view.toggle(pos),
            Update::Mode(mode, _) => {
                self.view.mode = mode;
                self.sync_window_checks();
                for (id, m) in [(LIST, Mode::List), (TREE, Mode::Tree), (APPS, Mode::Apps)] {
                    send(self.c(id), BM_SETCHECK, usize::from(mode == m), 0);
                    InvalidateRect(self.c(id), null(), 0);
                }
                self.view.rebuild();
            }
            Update::Freeze | Update::Sort => self.view.rebuild(),
        }
        self.lookup_files();
        if (switching || sample) && self.view.mode != Mode::List {
            if let Some(Identity::Process(k)) = &old {
                self.view.reveal(*k);
            }
        }
        let index = old.as_ref().and_then(|id| self.view.find(id));
        let count = self.view.order.len();
        if count_before != count {
            send(
                self.list,
                LVM_SETITEMCOUNT,
                count,
                (LVSICF_NOINVALIDATEALL | LVSICF_NOSCROLL) as isize,
            );
        }
        if self.selected_position() != index || (index.is_none() && old.is_some()) {
            self.select(index);
        }
        if count > 0 {
            if reset_scroll {
                send(
                    self.list,
                    LVM_ENSUREVISIBLE,
                    if switching { index.unwrap_or(0) } else { 0 },
                    0,
                );
            } else if top > 0 {
                if let Some(to) = anchor.as_ref().and_then(|id| self.view.find(id)) {
                    let mut r = RECT::default();
                    if send(self.list, LVM_GETITEMRECT, 0, ptr(&mut r)) != 0 {
                        let shift = (to as isize - send(self.list, LVM_GETTOPINDEX, 0, 0))
                            * (r.bottom - r.top) as isize;
                        if shift != 0 {
                            send(self.list, LVM_SCROLL, 0, shift);
                        }
                    }
                }
            }
        }
        if reset_scroll
            || (count == 0 && empty_before.is_some_and(|old| old != self.empty_table_message()))
            || (count_before != count && count_before.min(count) < top + visible)
            || send(self.list, LVM_GETTOPINDEX, 0, 0) as usize != top
        {
            InvalidateRect(self.list, null(), 1);
        } else {
            for (i, prior) in before.into_iter().enumerate() {
                let idx = i + top;
                self.refresh_row(idx, prior);
            }
        }
        if sample && index.is_none() {
            if matches!(old, Some(Identity::Unverified(..))) {
                self.note("Selection cleared. Process creation time unavailable.");
            } else if let Some(Identity::Process(key)) = &old {
                let present = self
                    .view
                    .snap
                    .as_ref()
                    .is_some_and(|s| s.rows.iter().any(|r| r.key == *key));
                self.note(if present {
                    "Selected process no longer matches."
                } else {
                    "Selected process exited."
                });
            }
        }
        let same_footer = (overview_only || (filtering && !self.stale()))
            && old == self.selected_id()
            && old_fallback == self.view.snap.as_ref().is_some_and(|s| s.fallback)
            && (count_before == 0) == (count == 0);
        if same_footer && was_measuring_cpu == self.view.waiting_for_cpu {
            if old.is_some() || self.selected.is_some() || self.expanded {
                self.sync_controls();
            }
            // Search changes the heading and count, while samples change the
            // graphs and sometimes the count. The native controls repaint
            // independently, including the filter button and navigation.
            let overview = RECT {
                left: if filtering || old_badge != self.badge_counts() {
                    self.nav_width()
                } else {
                    self.metric_left()
                },
                top: 0,
                right: if filtering {
                    self.metric_left()
                } else {
                    self.metric_damage_end(old_memory)
                },
                bottom: self.px(OVERVIEW),
            };
            InvalidateRect(self.h, &overview, 0);
            if was_searching != self.searching_files() {
                self.invalidate_status();
            }
            if sample && self.expanded {
                if let (Some(before), Some(after)) = (old_stats, self.selected_stats()) {
                    for (i, (prior, current)) in before.iter().zip(&after).enumerate() {
                        if prior != current {
                            InvalidateRect(self.h, &self.detail_card(i), 0);
                        }
                    }
                }
            }
        } else {
            self.sync();
        }
    }
    unsafe fn invalidate_status(&self) {
        let area = RECT {
            left: 0,
            top: self.height - self.px(STATUS),
            right: self.width,
            bottom: self.height,
        };
        InvalidateRect(self.h, &area, 0);
    }
    unsafe fn selected_stats(&self) -> Option<[Option<u64>; 5]> {
        if !self.expanded {
            return None;
        }
        let row = self.view.row(self.selected_position()?)?;
        // Match the card order and precision used by Canvas::render.
        Some([
            row.display_value(10),
            row.details.map(|d| d.private_bytes),
            row.display_value(8),
            row.details.map(|d| u64::from(d.session)),
            row.display_value(12),
        ])
    }
    fn badge_counts(&self) -> (usize, Option<usize>, usize) {
        (
            self.view.snap.as_ref().map_or(0, |s| s.rows.len()),
            (!self.view.filter.is_empty()).then_some(self.view.matches),
            self.view.alert_count,
        )
    }
    fn process_pace(&self) -> Pace {
        if self.independent_panel() || self.watch.is_some() {
            Pace::Eco
        } else if self.panel.is_some() && self.pace.holds_rows() {
            // The refresh selector belongs to the table. CPU history, Users
            // and App history still need a stream of process readings.
            Pace::Auto.effective(self.active_window)
        } else {
            self.pace.effective(self.active_window)
        }
    }
    fn manual_table(&self) -> bool {
        self.pace.holds_rows() && self.panel.is_none() && self.watch.is_none()
    }
    fn interval(&self) -> Duration {
        match self.process_pace() {
            Pace::Auto => Duration::from_secs(self.auto_seconds),
            // Give manual actions the same freshness limit as the five-second
            // automatic setting, even though no timer will trigger a scan.
            pace => pace.period().unwrap_or(Duration::from_secs(5)),
        }
    }
    fn interaction(&mut self) {
        if !self.paused
            && self.process_pace() == Pace::Auto
            && self
                .last_input
                .is_none_or(|t| t.elapsed() >= Duration::from_millis(400))
        {
            self.last_input = Some(Instant::now());
            let _ = self.workers.control.send(Control::Interact);
        }
    }
    fn sync_window_checks(&self) {
        let _ = self.workers.control.send(Control::CheckWindows(
            self.live_table() && self.view.check_windows(),
        ));
    }
    fn schedule(&mut self) {
        let next = (!self.paused && !self.compact_watch()).then(|| self.process_pace());
        if next != Some(Pace::Auto) {
            self.auto_seconds = 1;
        }
        let _ = self.workers.control.send(Control::Set(next));
        self.sync_window_checks();
    }
    fn stale(&self) -> bool {
        self.watch.is_some()
            || self.error
            || self.paused
            || self
                .view
                .snap
                .as_ref()
                .is_none_or(|s| s.at.elapsed() > self.interval() + Duration::from_secs(2))
    }
    unsafe fn sync(&mut self) {
        self.sync_controls();
        InvalidateRect(self.h, null(), 0);
    }
    unsafe fn sync_controls(&mut self) {
        if self.watch.is_some() || self.panel.is_some() {
            return;
        }
        let position = self.table_position();
        self.refresh_selection(position);
        let pos = position.filter(|_| self.review.is_none());
        let key = pos.and_then(|i| self.view.row(i)).map(|r| r.key);
        self.selected = key;
        for (id, show) in [
            (ACTIONS, pos.is_some()),
            (THREADS, key.is_some_and(|k| k.born != 0)),
        ] {
            if show && !self.ensure_footer_control(id) {
                continue;
            }
            let h = self.c(id);
            if !h.is_null() && (GetWindowLongW(h, GWL_STYLE) as u32 & WS_VISIBLE != 0) != show {
                ShowWindow(h, if show { SW_SHOWNA } else { SW_HIDE });
            }
            if show && id == THREADS {
                EnableWindow(h, (!self.stale() && !self.busy) as i32);
            }
        }
        let detail = if self.expanded { key } else { None };
        if detail.as_ref() != self.details_key.as_deref() {
            self.details_key = detail.map(std::sync::Arc::new);
            self.file_summary.clear();
            self.has_path = false;
            SetWindowTextW(
                self.c(PATH),
                if detail.is_some() {
                    w!("Reading path…")
                } else {
                    w!("Select a process")
                },
            );
            if let Some(k) = &self.details_key {
                self.workers
                    .request(Request::Path(std::sync::Arc::downgrade(k)));
            }
        }
        let can_use_path = self.has_path && !self.busy && !self.stale();
        for id in [COPY, LOCATION] {
            if !self.c(id).is_null() {
                EnableWindow(self.c(id), can_use_path as i32);
            }
        }
    }
    fn note(&mut self, s: &str) {
        self.notice = Some((s.into(), Instant::now()));
    }
    unsafe fn set_search_hint(&self, hint: *const u16) {
        control_label(self.h, SEARCH, hint);
        send(self.edit, EM_SETCUEBANNER, 1, hint as isize);
    }
    unsafe fn restore_search_hint(&self) {
        if self.review.is_some() {
            self.set_search_hint(w!("Search recent exits"));
        } else {
            self.set_search_hint(w!("Search name, PID or filter   ·   Ctrl+F"));
        }
    }

    // Programmatic edit notifications arrive while the window state is borrowed.
    // Synchronize the edit explicitly, then project just once for the requested view.
    unsafe fn read_search(&mut self) {
        let query = text(self.edit);
        let clear = self.c(CLEAR);
        let visible = GetWindowLongW(clear, GWL_STYLE) as u32 & WS_VISIBLE != 0;
        if visible == query.is_empty() {
            ShowWindow(clear, if query.is_empty() { SW_HIDE } else { SW_SHOWNA });
        }
        InvalidateRect(self.edit, null(), 0);
        let value = query.trim().to_lowercase();
        if let Some(r) = &mut self.review {
            r.list.filter = value;
        } else {
            let checking = self.view.check_windows();
            let previous = self.nav_page();
            self.view.filter = value;
            if self.nav_page() != previous {
                self.mark_navigation();
            }
            if self.view.check_windows() != checking {
                self.sync_window_checks();
            }
        }
        let filters = self.c(FILTERS);
        let active = self.query().contains([':', '<', '>']);
        if (send(filters, BM_GETCHECK, 0, 0) != 0) != active {
            send(filters, BM_SETCHECK, usize::from(active), 0);
            InvalidateRect(filters, null(), 0);
        }
    }
    unsafe fn set_search(&mut self, value: &str) {
        SetWindowTextW(self.edit, wide(value).as_ptr());
        SetFocus(self.edit);
        send(self.edit, EM_SETSEL, value.encode_utf16().count(), -1);
        self.command(SEARCH);
    }
    unsafe fn jump_to_tree(&mut self, parent: bool) {
        let Some(pos) = self.selected_position() else {
            return;
        };
        let key = if parent {
            self.view.process_parent(pos)
        } else {
            self.active()
        };
        let Some(key) = key else {
            self.note("No verified parent in the current list.");
            return;
        };
        if self.stale() {
            self.note("Waiting for fresh process data.");
            return;
        }
        SetWindowTextW(self.edit, w!(""));
        self.read_search();
        self.rebuild(Update::Mode(Mode::Tree, Some(key)));
        SetFocus(self.list);
    }
    fn suspended(&self, key: Key) -> bool {
        self.suspensions.iter().any(|g| g.key == key)
    }
    unsafe fn release_suspensions(&mut self, key: Option<Key>) {
        let n = self.suspensions.len();
        self.suspensions.retain(|g| key.is_some_and(|k| k != g.key));
        if n != self.suspensions.len() {
            self.note("Pulse released the suspension.");
            InvalidateRect(self.list, null(), 0);
            self.sync();
            let _ = self.workers.control.send(Control::Refresh);
        }
    }
    unsafe fn command(&mut self, id: usize) {
        if self.nav_page().is_some() {
            if id == NAV {
                self.nav_collapsed = !self.nav_collapsed;
                return self.layout();
            }
            if (NAV_FIRST..=NAV_LAST).contains(&id) {
                return self.navigate(id);
            }
        }
        if id == MINIMIZE_TRAY {
            if !self.paused {
                self.tray_enabled = !self.tray_enabled;
                if self.live_table() {
                    self.note(if self.tray_enabled {
                        "Minimize to see CPU and memory in the tray."
                    } else {
                        "Pulse will minimize to the taskbar."
                    });
                    self.invalidate_status();
                }
            }
            return;
        }
        if id == RESUME_ALL {
            return self.release_suspensions(None);
        }
        if id == RESUME && self.live_table() {
            if let Some(key) = self.active() {
                self.release_suspensions(Some(key));
            }
            return;
        }
        if self.panel.is_some() {
            match id {
                BACK => return self.close_panel(),
                FAMILY if self.family().is_some() => return self.close_panel(),
                PERF_REFRESH if self.family().is_some() => {
                    self.family_key(VK_F5);
                    return;
                }
                THREADS if self.threads().is_some() => return self.close_panel(),
                PERF_REFRESH if self.threads().is_some() => return self.refresh_threads(),
                SEARCH | CLEAR | PERF_REFRESH | SHOW_TREE | SWITCH_WINDOW | CLEAR_OWNER
                    if self.windows().is_some() =>
                {
                    return self.window_action(id)
                }
                APP_HISTORY if self.app_history().is_some() => return self.close_panel(),
                SEARCH | CLEAR | HIST_RESET | HIST_STOP | HIST_OPEN
                    if self.app_history().is_some() =>
                {
                    return self.history_action(id)
                }
                USERS if self.users().is_some() => return self.close_panel(),
                PERF_REFRESH if self.users().is_some() => {
                    self.users_key(VK_F5);
                    return;
                }
                FILE_DETAILS | FILE_SECURITY | COPY_HASH | COMMAND_LINE | PERF_REFRESH | COPY
                | LOCATION
                    if self.image_info().is_some() =>
                {
                    return self.image_action(id)
                }
                SEARCH | CLEAR | CAT_SETTINGS | CAT_REFRESH | CAT_HOLD | CAT_COPY | CAT_SHOW
                    if self.catalog().is_some() =>
                {
                    return self.catalog_command(id)
                }
                SERVICES | STARTUP_APPS if self.catalog().is_some() => return self.close_panel(),
                PERF_REFRESH if self.gpu().is_some() || self.scheduling().is_some() => {
                    self.performance_key(VK_F5, false);
                    return;
                }
                GPU_HOLD if self.gpu().is_some() => {
                    self.performance_key(VK_SPACE, false);
                    return;
                }
                NETWORK if self.network().is_some() => return self.close_panel(),
                NET_HOLD | NET_REFRESH | NET_COPY if self.network().is_some() => {
                    self.network_key(
                        match id {
                            NET_HOLD => VK_SPACE,
                            NET_REFRESH => VK_F5,
                            _ => VK_C,
                        },
                        id == NET_COPY,
                    );
                    return;
                }
                SPIKES if self.file_lookup().is_none() && !self.independent_panel() => {
                    return self.close_panel()
                }
                FILE_REFRESH => return self.refresh_file(),
                CLEAR_SPIKES if self.file_lookup().is_none() && !self.independent_panel() => {
                    self.history.clear();
                    self.spikes.clear();
                    self.spike_action(spikes::Hit::Live);
                    return;
                }
                TOP | THEME | SYSTEM_THEME | DARK_THEME | LIGHT_THEME => {}
                _ => return,
            }
        }
        if self.review.is_some() {
            match id {
                RECENT | BACK => return self.close_exits(),
                CLEAR_EXITS => return self.clear_exits(),
                SEARCH | CLEAR | RATE | REFRESH_NOW | TOP | THEME | SYSTEM_THEME | DARK_THEME
                | LIGHT_THEME => {}
                _ => return,
            }
        }
        if self.watch.is_some()
            && !matches!(
                id,
                BACK | PROCESSORS
                    | MEMORY_VIEW
                    | TRAFFIC
                    | KERNEL
                    | GROUP_CORES
                    | EXPAND_CPU
                    | TOP
                    | THEME
                    | SYSTEM_THEME
                    | DARK_THEME
                    | LIGHT_THEME
            )
        {
            return;
        }
        match id {
            columns::IO
            | columns::RESET
            | columns::NEWEST
            | columns::MEMORY
            | columns::REBASE
            | columns::FIRST..=columns::LAST => self.change_columns(id),
            PIN if self.live_table() && !self.busy && !self.stale() => {
                if let Some(pos) = self.selected_position() {
                    if let Some(pinned) = self.view.toggle_pin(pos) {
                        self.refresh_pin_count();
                        self.rebuild(Update::Sort);
                        if let Some(index) = self.selected_position() {
                            send(self.list, LVM_ENSUREVISIBLE, index, 0);
                        }
                        self.note(if pinned {
                            "Added to Pinned."
                        } else {
                            "Pin removed."
                        });
                    }
                }
            }
            THREADS => self.show_threads(),
            FAMILY => self.show_family(),
            WINDOWS => self.show_windows(None),
            APP_HISTORY => self.show_app_history(),
            USERS => self.show_users(),
            IMAGE_INFO => self.show_image_info(),
            PROCESS_GPU => self.show_gpu(true),
            GPU => self.show_gpu(false),
            SCHEDULING => self.show_scheduling(),
            NETWORK => self.show_network(),
            STARTUP_APPS => self.show_catalog(crate::catalog::Kind::Startup, ""),
            SERVICES => self.show_catalog(crate::catalog::Kind::Services, ""),
            HOSTED_SERVICES if !self.stale() => {
                if let Some(key) = self.active() {
                    self.show_catalog(crate::catalog::Kind::Services, &format!("pid:{}", key.pid));
                }
            }
            SPIKES => self.show_spikes(spikes::Hit::Peak),
            RECENT => self.show_exits(),
            MONITOR | PROCESSORS | TRAFFIC | MEMORY_VIEW => self.system_page(id),
            EXPAND_CPU => {
                if let Some(charts) = self.processor_charts_mut() {
                    charts.toggle_expanded();
                }
            }
            GROUP_CORES => {
                if let Some(charts) = self.processor_charts_mut().filter(|g| g.can_group()) {
                    charts.grouped = !charts.grouped;
                }
            }
            KERNEL => {
                if let Some(focus::Monitor {
                    target: focus::Target::System(history),
                    ..
                }) = &mut self.watch
                {
                    if history.processors.is_some() {
                        history.kernel = !history.kernel;
                    }
                }
            }
            WATCH_PINS if self.live_table() && !self.busy && !self.stale() => self.watch_pins(),
            WATCH if !self.stale() && !self.busy => {
                if let Some(key) = self.active().filter(|k| k.born != 0) {
                    self.watch_token = self.watch_token.wrapping_add(1);
                    self.busy = true;
                    self.workers.request(Request::Watch(key, self.watch_token));
                    self.sync_controls();
                }
            }
            BACK => self.leave_watch(),
            THEME | SYSTEM_THEME | LIGHT_THEME | DARK_THEME if !self.theme.contrast => {
                self.override_dark = match id {
                    SYSTEM_THEME => None,
                    LIGHT_THEME => Some(false),
                    DARK_THEME => Some(true),
                    _ => Some(!self.theme.dark),
                };
                self.apply_theme();
            }
            LIST | TREE | APPS => {
                let mode = match id {
                    TREE => Mode::Tree,
                    APPS => Mode::Apps,
                    _ => Mode::List,
                };
                self.rebuild(Update::Mode(mode, None));
            }
            SHOW_TREE | PARENT => self.jump_to_tree(id == PARENT),
            CLEAR => self.set_search(""),
            SEARCH => {
                checkpoint!("filter_start");
                self.read_search();
                self.rebuild(Update::Filter);
                checkpoint!("filter_end");
                return;
            }
            REFRESH_NOW => {
                if !self.paused {
                    let _ = self.workers.control.send(Control::Refresh);
                }
                return;
            }
            RATE => {
                let rate = send(self.c(RATE), CB_GETCURSEL, 0, 0) as usize;
                self.pace = match rate {
                    1 => Pace::Live,
                    2 => Pace::Eco,
                    3 => Pace::Manual,
                    4 => Pace::Graphs,
                    _ => Pace::Auto,
                };
                if self.pace != Pace::Graphs {
                    self.resume_rate = rate;
                }
                self.manual_expired = false;
                self.schedule();
                if self.table_len() == 0 {
                    InvalidateRect(self.list, null(), 0);
                }
                if self.manual_table() && self.view.snap.is_none() {
                    let _ = self.workers.control.send(Control::Refresh);
                }
                self.sync();
            }
            FREEZE => {
                self.view.set_frozen(!self.view.frozen);
                self.rebuild(Update::Freeze);
            }
            TOP => {
                let top = !self.is_topmost();
                SetWindowPos(
                    self.h,
                    if top { HWND_TOPMOST } else { HWND_NOTOPMOST },
                    0,
                    0,
                    0,
                    0,
                    SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                );
            }
            DETAILS => {
                if !self.expanded
                    && ![DETAILS, PATH, COPY, LOCATION]
                        .into_iter()
                        .all(|id| self.ensure_footer_control(id))
                {
                    self.sync();
                    return;
                }
                self.expanded = !self.expanded;
                if !self.expanded
                    && [DETAILS, PATH, COPY, LOCATION]
                        .iter()
                        .any(|&id| self.c(id) == GetFocus())
                {
                    SetFocus(self.list);
                }
                self.layout();
                self.sync();
            }
            COPY_PID => {
                if let Some(key) = self.active() {
                    self.copy(&key.pid.to_string(), "Process ID copied.");
                }
            }
            COPY | LOCATION if !self.busy && !self.stale() => {
                let Some(key) = self.active().filter(|k| k.born != 0) else {
                    return;
                };
                if id == COPY && self.has_path && self.details_key.as_deref() == Some(&key) {
                    self.copy(&text(self.c(PATH)), "Path copied.");
                } else {
                    self.busy = true;
                    self.workers.request(if id == COPY {
                        Request::CopyPath(key)
                    } else {
                        Request::Reveal(key)
                    });
                    self.sync_controls();
                }
            }
            MANAGE_WINDOWS | END if !self.busy && !self.stale() => {
                let Some(key) = self.active() else { return };
                let Some(_) = self
                    .view
                    .locate(key)
                    .and_then(|i| self.view.row(i))
                    .filter(|r| r.actionable())
                else {
                    return;
                };
                if id == MANAGE_WINDOWS {
                    return self.show_windows(Some(key));
                }
                self.busy = true;
                self.note("Ending process…");
                self.workers.request(Request::End(key));
                self.sync();
            }
            _ => {}
        }
        InvalidateRect(self.h, null(), 0);
    }
    unsafe fn toggle_pause(&mut self) {
        let pause = self.session.held() || IsIconic(self.h) != 0;
        if pause != self.paused {
            self.paused = pause;
            if pause {
                self.overview = None;
                self.hide_command();
                if let Some(panel::Page::Family(v)) = self.panel.as_mut().map(|p| &mut p.page) {
                    v.history.clear();
                }
            }
            self.thread_pause(pause);
            self.pause_windows(pause);
            self.watch_pause(pause);
            self.gpu_pause(pause);
            if let Some(c) = self.catalog_mut() {
                if pause {
                    c.pending = None;
                    c.jump = None;
                } else if !c.hold {
                    self.poll_catalog(true);
                }
            }
            if let Some(n) = self.network_mut() {
                if pause {
                    n.pending = None;
                } else if !n.hold {
                    self.poll_network(true);
                }
            }
            if pause {
                self.app_log = self.app_history().map(|_| Box::default());
                self.project_history();
                self.spikes.clear();
                self.set_cursor(None);
                self.clear_exits();
                KillTimer(self.h, 1);
            } else {
                self.error = true;
                // Discard any result still in flight from before the pause.
                self.resumed_at = Some(Instant::now());
                self.preview_free = None;
                self.history.clear();
                SetTimer(self.h, 1, 1000, None);
            }
            self.schedule();
            self.sync();
        }
    }
    unsafe fn sort_by(&mut self, col: usize) {
        if !self.table_columns().contains(col) {
            return;
        }
        if let Some(review) = &mut self.review {
            let list = &mut review.list;
            list.desc = if list.sort == col {
                !list.desc
            } else {
                col >= 2
            };
            list.sort = col;
            self.arrow();
            InvalidateRect(self.header(), null(), 0);
            self.rebuild(Update::Sort);
            return;
        }
        self.view.desc = if self.view.sort == col {
            !self.view.desc
        } else {
            col >= 2
        };
        self.view.sort = col;
        self.view.set_frozen(false);
        self.arrow();
        InvalidateRect(self.header(), null(), 0);
        self.rebuild(Update::Sort);
    }
    unsafe fn notify(&mut self, l: isize) -> isize {
        let hdr = &*(l as *const NMHDR);
        if hdr.hwndFrom != self.list {
            return 0;
        }
        match hdr.code {
            LVN_GETDISPINFOW => {
                let item = &mut (*(l as *mut NMLVDISPINFOW)).item;
                if item.mask & LVIF_TEXT != 0 && item.cchTextMax > 0 && !item.pszText.is_null() {
                    let pos = item.iItem as usize;
                    let Some(col) = self.table_columns().id(item.iSubItem as usize) else {
                        return 0;
                    };
                    let label = if self.review.is_some() {
                        self.exit_at(pos)
                            .map(|e| e.label(col, Instant::now()))
                            .unwrap_or_default()
                    } else {
                        self.view.label(pos, col)
                    };
                    let dest =
                        std::slice::from_raw_parts_mut(item.pszText, item.cchTextMax as usize);
                    let mut i = 0;
                    for c in label.encode_utf16().take(dest.len() - 1) {
                        dest[i] = c;
                        i += 1;
                    }
                    dest[i] = 0;
                }
            }
            LVN_COLUMNCLICK => {
                let col = (*(l as *const NMLISTVIEW)).iSubItem as usize;
                if let Some(id) = self.table_columns().id(col) {
                    self.sort_by(id);
                }
            }
            LVN_ITEMCHANGED | LVN_ODSTATECHANGED => {
                PostMessageW(self.h, SYNC, 0, 0);
            }
            NM_CLICK | NM_DBLCLK if self.review.is_none() => {
                let click = &*(l as *const NMITEMACTIVATE);
                let Ok(i) = usize::try_from(click.iItem) else {
                    return 0;
                };
                if click.iSubItem == 0 && self.view.branch(i).is_some() {
                    let mut bounds = RECT {
                        left: LVIR_LABEL as i32,
                        ..Default::default()
                    };
                    send(self.list, LVM_GETITEMRECT, i, ptr(&mut bounds));
                    let marker = bounds.left + self.px(14 * self.view.depth(i) as i32);
                    let on_marker = click.ptAction.x >= marker - self.px(3)
                        && click.ptAction.x < marker + self.px(21);
                    if on_marker {
                        if hdr.code == NM_CLICK {
                            self.rebuild(Update::Toggle(i));
                        }
                        return 0;
                    }
                }
                if hdr.code == NM_DBLCLK {
                    if self.view.row(i).is_none() {
                        self.rebuild(Update::Toggle(i));
                    } else if self.active().is_some() && !self.expanded {
                        self.command(DETAILS);
                    }
                }
            }
            NM_CUSTOMDRAW => return self.draw_cell(&mut *(l as *mut NMLVCUSTOMDRAW)),
            _ => {}
        }
        0
    }
    fn over_memory_view(&self, pt: POINT) -> bool {
        let Some(history) = self.system_history() else {
            return false;
        };
        let p = |v| self.px(v);
        if history.memory.is_some() {
            return (self.page_width() - p(165)..self.page_width() - p(12)).contains(&pt.x)
                && (p(53)..p(94)).contains(&pt.y);
        }
        history.processors.is_none()
            && history.traffic.is_none()
            && (self.page_width() / 2 + p(6)..self.page_width() - p(18)).contains(&pt.x)
            && (p(100)..self.height - p(68)).contains(&pt.y)
    }
    fn over_traffic(&self, pt: POINT) -> bool {
        let Some(history) = self.system_history() else {
            return false;
        };
        let p = |v| self.px(v);
        (p(53)..p(94)).contains(&pt.y)
            && if history.traffic.is_some() {
                (self.page_width() - p(165)..self.page_width() - p(12)).contains(&pt.x)
            } else {
                history.processors.is_none()
                    && history.memory.is_none()
                    && (self.page_width() - p(275)..self.page_width() - p(165)).contains(&pt.x)
            }
    }
    fn over_processors(&self, pt: POINT) -> bool {
        let Some(history) = self.system_history() else {
            return false;
        };
        let p = |v| self.px(v);
        if history.traffic.is_some() || history.memory.is_some() {
            return false;
        }
        let link_width = if history.processors.is_some() {
            112
        } else {
            165
        };
        ((self.page_width() - p(link_width)..self.page_width() - p(12)).contains(&pt.x)
            && (p(53)..p(94)).contains(&pt.y))
            || (history.processors.is_none()
                && (p(18)..self.page_width() / 2 - p(6)).contains(&pt.x)
                && (p(100)..self.height - p(68)).contains(&pt.y))
    }
    fn over_metrics(&self, pt: POINT) -> bool {
        self.watch.is_none()
            && self.review.is_none()
            && self.panel.is_none()
            && !self.busy
            && !self.paused
            && pt.x >= self.metric_left()
            && pt.x < self.width - self.px(12)
            && pt.y >= self.px(6)
            && pt.y < self.px(56)
    }
    unsafe fn message(&mut self, m: u32, w: usize, l: isize) -> Option<isize> {
        match m {
            WM_DRAWITEM | WM_MEASUREITEM | WM_MENUCHAR if self.active_menu.is_some() => {
                return self.menu_message(m, w, l);
            }
            WM_SETCURSOR if w as HWND == self.h && (l & 0xffff) == HTCLIENT as isize => {
                let mut pt = POINT::default();
                if GetCursorPos(&mut pt) != 0
                    && ScreenToClient(self.h, &mut pt) != 0
                    && self.page_point(&mut pt)
                    && (self.user_leader_at(pt).is_some()
                        || self.over_metrics(pt)
                        || self.over_alerts(pt)
                        || self.image_hit(pt).is_some()
                        || self.file_hit(pt).is_some()
                        || self.spike_hit(pt).is_some()
                        || self.over_memory_view(pt)
                        || self.over_traffic(pt)
                        || self.traffic_device_at(pt, true).is_some()
                        || self.traffic_marker(pt).is_some()
                        || self.over_processors(pt)
                        || self.processor_switch(pt)
                        || self.processor_marker(pt).is_some()
                        || self.processor_step(pt).is_some()
                        || self.processor_at(pt).is_some())
                {
                    SetCursor(LoadCursorW(null_mut(), IDC_HAND));
                    return Some(1);
                }
                return None;
            }
            WM_LBUTTONDOWN | WM_LBUTTONDBLCLK => {
                let mut pt = POINT {
                    x: l as i16 as i32,
                    y: (l >> 16) as i16 as i32,
                };
                if !self.page_point(&mut pt) {
                    return Some(0);
                }
                if self.panel.is_some() {
                    if self.family().is_some() {
                        self.family_click(pt, m == WM_LBUTTONDBLCLK);
                    } else if self.threads().is_some() {
                        self.thread_click(pt);
                    } else if self.windows().is_some() {
                        self.window_click(pt, m == WM_LBUTTONDBLCLK);
                    } else if self.app_history().is_some() {
                        self.history_click(pt);
                    } else if self.users().is_some() {
                        self.users_click(pt);
                    } else if self.image_info().is_some() {
                        self.image_click(pt);
                    } else if self.gpu().is_some() || self.scheduling().is_some() {
                        self.performance_click(pt);
                    } else if self.catalog().is_some() {
                        self.catalog_click(pt);
                    } else if self.network().is_some() {
                        self.network_click(pt);
                    } else if let Some(hit) = self.file_hit(pt) {
                        self.file_action(hit);
                    } else if let Some(hit) = self.spike_hit(pt) {
                        self.spike_action(hit);
                    }
                } else if self.over_alerts(pt) {
                    if m == WM_LBUTTONDOWN && !self.busy && !self.paused {
                        self.set_search(if self.query() == "is:alert" {
                            ""
                        } else {
                            "is:alert"
                        });
                    }
                } else if let Some(hit) = self.spike_from_header(pt) {
                    self.show_spikes(hit);
                } else if self.over_metrics(pt) {
                    self.command(MONITOR);
                } else if self.over_memory_view(pt) {
                    self.command(MEMORY_VIEW);
                } else if self.over_traffic(pt) {
                    self.command(TRAFFIC);
                } else if let Some(group) = self.traffic_device_at(pt, true) {
                    if m == WM_LBUTTONDOWN {
                        PostMessageW(self.h, WM_COMMAND, menu::devices::command(group), 0);
                    }
                } else if let Some(marker) = self.traffic_marker(pt) {
                    if let Some(charts) = self.traffic_mut() {
                        charts.marker = marker;
                        InvalidateRect(self.h, null(), 0);
                    }
                } else if self.over_processors(pt) {
                    self.command(
                        if self
                            .system_history()
                            .and_then(|h| h.processors.as_ref())
                            .is_some_and(|g| g.expanded)
                        {
                            EXPAND_CPU
                        } else {
                            PROCESSORS
                        },
                    );
                } else if let Some(marker) = self.processor_marker(pt) {
                    if let Some(charts) = self.processor_charts_mut() {
                        charts.marker = marker;
                        InvalidateRect(self.h, null(), 0);
                    }
                } else if let Some(forward) = self.processor_step(pt) {
                    if let Some(charts) = self.processor_charts_mut() {
                        charts.step(forward);
                        InvalidateRect(self.h, null(), 0);
                    }
                } else if self.processor_switch(pt) {
                    self.command(GROUP_CORES);
                } else if let Some(index) = self.processor_at(pt) {
                    if let Some(charts) = self.processor_charts_mut() {
                        if m == WM_LBUTTONDBLCLK {
                            charts.select_tile(Some(index));
                            charts.toggle_expanded();
                        } else {
                            charts.select_tile(
                                (charts.selected_tile() != Some(index)).then_some(index),
                            );
                        }
                        InvalidateRect(self.h, null(), 0);
                    }
                } else if self.watch.is_none() && PtInRect(&self.search_box(), pt) != 0 {
                    SetFocus(self.edit);
                    InvalidateRect(self.h, null(), 0);
                }
            }
            WM_DROPFILES => self.drop_file(w as _),
            WM_MOUSEWHEEL if self.family().is_some() => {
                let delta = (w >> 16) as i16;
                if delta != 0 {
                    self.family_key(if delta > 0 { VK_UP } else { VK_DOWN });
                }
            }
            WM_MOUSEWHEEL if self.threads().is_some() => {
                let delta = (w >> 16) as i16;
                if delta != 0 {
                    self.thread_key(if delta > 0 { VK_UP } else { VK_DOWN });
                }
            }
            WM_MOUSEWHEEL if self.windows().is_some() => {
                let delta = (w >> 16) as i16;
                if delta != 0 {
                    self.window_key(if delta > 0 { VK_UP } else { VK_DOWN }, false, GetFocus());
                }
            }
            WM_MOUSEWHEEL if self.app_history().is_some() => {
                let delta = (w >> 16) as i16;
                if delta != 0 {
                    self.history_key(if delta > 0 { VK_UP } else { VK_DOWN }, false);
                }
            }
            WM_MOUSEWHEEL if self.users().is_some() => {
                let delta = (w >> 16) as i16;
                if delta != 0 {
                    self.users_key(if delta > 0 { VK_UP } else { VK_DOWN });
                }
            }
            WM_MOUSEWHEEL if self.catalog().is_some() => {
                let delta = (w >> 16) as i16;
                if delta != 0 {
                    self.catalog_key(if delta > 0 { VK_UP } else { VK_DOWN }, false);
                }
            }
            WM_MOUSEWHEEL if self.network().is_some() => {
                let delta = (w >> 16) as i16;
                if delta != 0 {
                    self.network_key(if delta > 0 { VK_UP } else { VK_DOWN }, false);
                }
            }
            WM_MOUSEWHEEL if self.file_lookup().is_some() => {
                let delta = (w >> 16) as i16;
                if delta != 0 {
                    self.file_key(if delta > 0 { VK_UP } else { VK_DOWN });
                }
            }
            WM_GETMINMAXINFO => {
                let v = &mut *(l as *mut MINMAXINFO);
                v.ptMinTrackSize = if self.compact_watch() {
                    POINT {
                        x: self.px(485),
                        y: self.px(self.group_size().map_or(340, |n| (166 + 40 * n).max(340))),
                    }
                } else {
                    POINT {
                        x: self.px(770),
                        y: self.px(530),
                    }
                };
            }
            WM_DPICHANGED => {
                self.scale((w & 0xffff) as i32);
                let r = *(l as *const RECT);
                SetWindowPos(
                    self.h,
                    null_mut(),
                    r.left,
                    r.top,
                    r.right - r.left,
                    r.bottom - r.top,
                    SWP_NOACTIVATE | SWP_NOZORDER,
                );
                self.layout();
            }
            WM_ACTIVATE => {
                self.active_window = (w & 0xffff) != WA_INACTIVE as usize;
                self.schedule();
                self.sync();
                return None;
            }
            WM_SIZE => {
                let was_paused = self.paused;
                self.toggle_pause();
                if w == SIZE_MINIMIZED as usize {
                    if !was_paused && self.tray_enabled && !self.session.held() {
                        PostMessageW(self.h, tray::HIDE, 0, 0);
                    }
                } else {
                    if self.tray.is_some() && IsIconic(self.h) != 0 {
                        return Some(0);
                    }
                    self.tray = None;
                    // The first ShowWindow can repeat the size laid out in new().
                    // Restores and real resizes still need the full repaint.
                    if !was_paused
                        && (l & 0xffff) as i32 == self.width
                        && ((l >> 16) & 0xffff) as i32 == self.height
                    {
                        return None;
                    }
                    self.layout();
                }
            }
            INITIAL_SESSION | WM_WTSSESSION_CHANGE | WM_POWERBROADCAST => {
                let held = self.session.held();
                match m {
                    INITIAL_SESSION => self.session.initial(w != 0, l != 0),
                    WM_WTSSESSION_CHANGE => self.session.change(w as u32),
                    _ => self.session.power(w as u32),
                }
                if held != self.session.held() {
                    self.toggle_pause();
                    self.tray_tick(true);
                }
                if m == WM_POWERBROADCAST {
                    return Some(1);
                }
            }
            WM_DISPLAYCHANGE => {
                self.overview = None;
                InvalidateRect(self.h, null(), 0);
                return None;
            }
            WM_SETTINGCHANGE | WM_SYSCOLORCHANGE => {
                let contrast = self.theme.contrast;
                self.apply_theme();
                if self.theme.contrast != contrast {
                    self.layout();
                }
                return None;
            }
            icons::READY => self.refresh_icons(),
            WM_TIMER if w == tray::TIMER => self.tray_tick(false),
            WM_TIMER if self.paused => {}
            WM_TIMER if self.watch.is_some() => self.watch_tick(),
            WM_TIMER => {
                self.poll_gpu();
                if !self.suspensions.is_empty() {
                    let old = self.suspensions.len();
                    self.suspensions.retain(|g| g.live());
                    if self.suspensions.len() != old {
                        InvalidateRect(self.h, null(), 0);
                    }
                }
                self.poll_network(false);
                self.poll_catalog(false);
                self.poll_users(false);
                self.poll_windows(false);
                if self.exits.len() != 0 {
                    if self.review.is_some() {
                        let key = self.exit_key();
                        if self.exits.expire(Instant::now()) {
                            self.project_exits(key, false);
                        } else {
                            self.refresh_ages();
                        }
                    } else {
                        self.exits.expire(Instant::now());
                    }
                }
                self.refresh_icons();
                if self
                    .notice
                    .as_ref()
                    .is_some_and(|(_, t)| t.elapsed().as_secs() > 3)
                {
                    self.notice = None;
                    InvalidateRect(self.h, null(), 0);
                }
                if self.stale() {
                    if self.workers.sample.lock().unwrap().is_some() {
                        PostMessageW(self.h, SAMPLE, 0, 0);
                    }
                    // Update disabled actions once. A stationary snapshot
                    // must not cause a full-window repaint every second.
                    if !self.manual_table() || !self.manual_expired {
                        self.manual_expired = self.manual_table();
                        if self.manual_expired {
                            if self.table_len() == 0 {
                                InvalidateRect(self.list, null(), 0);
                            }
                            self.sync_controls();
                            self.invalidate_status();
                        } else {
                            self.sync();
                        }
                    }
                }
            }
            PROBE => {
                let pending = self.workers.probe.lock().unwrap().take();
                // A preview never changes table timestamps, rates, rankings or
                // action eligibility. Only the two overview cards need paint.
                if let Some(probe) = pending.filter(|p| {
                    self.resumed_at.is_none_or(|t| p.point.0 >= t)
                        && self.panel.is_none()
                        && self.watch.is_none()
                        && !self.paused
                        && (self.pace == Pace::Graphs
                            || (self.process_pace() == Pace::Auto && !self.stale()))
                        && self.history.last().is_none_or(|last| last.0 < p.point.0)
                }) {
                    let memory = self.memory_frame();
                    self.history.retain(|p| {
                        probe.point.0.saturating_duration_since(p.0) <= Duration::from_secs(60)
                    });
                    self.history.push(probe.point);
                    self.preview_free = Some(probe.free);
                    let metrics = RECT {
                        left: self.metric_left(),
                        top: 0,
                        right: self.metric_damage_end(memory),
                        bottom: self.px(OVERVIEW),
                    };
                    InvalidateRect(self.h, &metrics, 0);
                }
            }
            SAMPLE => {
                let pending = self.workers.sample.lock().unwrap().take();
                // An automatic scan already in flight must not move held rows.
                let pending = pending.filter(|s| {
                    self.resumed_at.is_none_or(|t| s.started >= t)
                        && (!self.manual_table() || s.manual)
                });
                if !self.paused && !self.compact_watch() {
                    match pending {
                        Some(Sample {
                            started,
                            snapshot: Some(s),
                            interval,
                            auto_seconds,
                            between,
                            ..
                        }) => {
                            self.manual_expired = false;
                            let before = self.auto_seconds;
                            let memory = self.memory_frame();
                            self.spikes.record(&s, interval);
                            if self.preview_free.take().is_some() {
                                merge_probes(&mut self.history, &between, started);
                            } else {
                                self.history.extend(between);
                            }
                            // Check the outgoing snapshot against its own deadline.
                            // Waking from 5 s to 1 s does not make a timely table stale.
                            self.rebuild(Update::Sample(s, memory));
                            self.auto_seconds = if self.process_pace() == Pace::Auto {
                                auto_seconds
                            } else {
                                1
                            };
                            self.finish_host_jump(started);
                            checkpoint!("rows");
                            if self.manual_table() {
                                if self.table_len() == 0 {
                                    InvalidateRect(self.list, null(), 0);
                                }
                                self.sync();
                            } else if before != self.auto_seconds && self.live_table() {
                                self.invalidate_status();
                            }
                        }
                        Some(Sample { snapshot: None, .. }) => {
                            if self.catalog_mut().is_some_and(|c| c.jump.take().is_some()) {
                                self.note("Process list unavailable. Refresh and retry.");
                            }
                            self.spikes.clear();
                            self.history.clear();
                            if let Some(panel::Page::Family(v)) =
                                self.panel.as_mut().map(|p| &mut p.page)
                            {
                                v.history.clear();
                            }
                            self.clear_exits();
                            self.auto_seconds = 1;
                            self.error = true;
                            if self.view.snap.is_none() {
                                InvalidateRect(self.list, null(), 0);
                            }
                            self.sync();
                        }
                        None => {}
                    }
                }
            }
            DONE => {
                let mut changed = false;
                while let Some(reply) = self.workers.reply() {
                    if let Reply::Lookup(field, data) = reply {
                        let was_searching = self.searching_files();
                        self.lookup_pending = false;
                        if self.live_table() && !self.paused && self.view.accept_files(field, data)
                        {
                            self.rebuild(Update::FileResults);
                            if self.table_len() == 0 {
                                InvalidateRect(self.list, null(), 0);
                            }
                        } else {
                            self.lookup_files();
                            if !self.lookup_pending && self.live_table() && self.table_len() == 0 {
                                InvalidateRect(self.list, null(), 0);
                            }
                        }
                        if was_searching != self.searching_files() {
                            self.invalidate_status();
                        }
                        continue;
                    }
                    if let Reply::Windows(id, data) = reply {
                        changed |= self.windows_reply(id, data);
                        continue;
                    }
                    if let Reply::Catalog(id, data) = reply {
                        changed |= self.catalog_reply(id, data);
                        continue;
                    }
                    if let Reply::Network(id, result) = reply {
                        changed |= self.network_reply(id, result);
                        continue;
                    }
                    if let Reply::WatchGroup(token, batch) = reply {
                        changed |= self.group_reply(token, batch);
                        continue;
                    }
                    changed = true;
                    match reply {
                        Reply::Sessions(token, names) => self.users_reply(token, names),
                        Reply::Command(token, result) => self.command_reply(token, result),
                        Reply::Threads(key, result) => self.thread_reply(key, result),
                        Reply::Image(key, result) => self.image_reply(key, result),
                        Reply::Suspended(result) => {
                            self.busy = false;
                            match result {
                                Ok(guard) if guard.live() => {
                                    self.suspensions.push(guard);
                                    InvalidateRect(self.list, null(), 0);
                                    self.note(
                                        "Suspended. Right-click to resume or use … → Resume all.",
                                    );
                                }
                                Ok(_) => self.note("Process already exited."),
                                Err(error) => self.note(error),
                            }
                        }
                        Reply::Adapters(id, list) => self.gpu_adapters(id, list),
                        Reply::Gpu(id, sample) => self.gpu_reply(id, sample),
                        Reply::Scheduling(id, result) => self.scheduling_reply(id, result),
                        Reply::ServiceHost(id, result) => self.host_reply(id, result),
                        Reply::Owners(id, result) => self.file_reply(id, result),
                        Reply::Memory(token, at, sample) => self.memory_reply(token, at, sample),
                        Reply::Traffic(token, sample) => self.traffic_reply(token, sample),
                        Reply::System(token, at, sample, cores) => {
                            self.system_reply(token, at, sample, cores)
                        }
                        Reply::Watch(k, token, result) => self.watch_reply(k, token, result),
                        Reply::Path(k, result, summary)
                            if self.details_key.as_deref() == Some(&k) =>
                        {
                            self.file_summary = summary;
                            self.has_path = result.is_ok();
                            let path = result.as_deref().unwrap_or_else(|s| s);
                            SetWindowTextW(self.c(PATH), wide(path).as_ptr());
                        }
                        Reply::CopyPath(k, result) => {
                            self.busy = false;
                            if self.active() != Some(k) || self.stale() {
                                self.note("Selection changed. Nothing copied.");
                            } else {
                                match result {
                                    Ok(path) => self.copy(&path, "Path copied."),
                                    Err(error) => self.note(error),
                                }
                            }
                        }
                        Reply::WindowClose(msg) => {
                            self.busy = false;
                            if self.windows().is_some() {
                                self.note(msg);
                                self.poll_windows(true);
                            }
                        }
                        Reply::EndTree(result) => {
                            self.busy = false;
                            match result {
                                Ok(msg) => self.note(&msg),
                                Err(reason) => self.note(&format!("Canceled  ·  {reason}")),
                            }
                            if !self.manual_table() && !self.paused {
                                let _ = self.workers.control.send(Control::Refresh);
                            }
                        }
                        Reply::Action(msg) => {
                            self.busy = false;
                            self.note(msg);
                        }
                        _ => {}
                    }
                }
                if changed {
                    if self.watch.is_some() {
                        // Only the monitor content changes on a counter reply.
                        let area = RECT {
                            left: self.nav_width(),
                            top: 0,
                            right: self.width,
                            bottom: self.height,
                        };
                        InvalidateRect(self.h, &area, 0);
                    } else {
                        self.sync();
                    }
                }
            }
            WM_COMMAND => {
                let id = w & 0xffff;
                if id == SEARCH && matches!((w >> 16) as u32, EN_SETFOCUS | EN_KILLFOCUS) {
                    let mut r = self.search_box();
                    if self.panel.is_some() {
                        OffsetRect(&mut r, self.nav_width(), 0);
                    }
                    InvalidateRect(self.h, &r, 0);
                }
                if (id == SEARCH && w >> 16 == EN_CHANGE as usize)
                    || (id == RATE && w >> 16 == CBN_SELCHANGE as usize)
                    || (id != SEARCH && id != RATE && w >> 16 == 0)
                {
                    self.command(id);
                }
            }
            SYNC => self.sync(),
            WM_NOTIFY => return Some(self.notify(l)),
            WM_PAINT => self.paint(),
            WM_ERASEBKGND => return Some(1),
            WM_CTLCOLOREDIT | WM_CTLCOLORSTATIC | WM_CTLCOLORLISTBOX => {
                let dc = w as HDC;
                let bg = if l as HWND == self.c(PATH) {
                    self.theme.bg
                } else {
                    self.theme.panel
                };
                SetBkMode(dc, OPAQUE as i32);
                SetBkColor(dc, bg);
                SetTextColor(dc, self.theme.text);
                SetDCBrushColor(dc, bg);
                return Some(GetStockObject(DC_BRUSH) as isize);
            }
            _ => return None,
        }
        Some(0)
    }
    unsafe fn focus_result(&mut self, pos: usize) {
        SetFocus(self.list);
        self.select(Some(pos));
        send(self.list, LVM_ENSUREVISIBLE, pos, 0);
        self.sync();
    }
    unsafe fn key(&mut self, msg: &MSG) -> bool {
        let ctrl = GetKeyState(VK_CONTROL as i32) < 0;
        let key = msg.wParam as u16;
        let focus = msg.hwnd;
        if !ctrl
            && matches!(
                key,
                VK_RETURN | VK_SPACE | VK_HOME | VK_END | VK_UP | VK_DOWN
            )
            && self.nav_key(msg)
        {
            return true;
        }
        if ctrl {
            if key == VK_I && GetKeyState(VK_SHIFT as i32) < 0 && self.live_table() {
                if msg.lParam & (1 << 30) == 0 {
                    PostMessageW(self.h, WM_COMMAND, menu::leaders::OPEN, 0);
                }
                return true;
            }
            if key == VK_E
                && GetKeyState(VK_SHIFT as i32) >= 0
                && (self.live_table() || self.review.is_some())
            {
                if msg.lParam & (1 << 30) == 0 {
                    PostMessageW(self.h, WM_COMMAND, EXPORT, 0);
                }
                return true;
            }
            if matches!(key, VK_R | VK_B) && GetKeyState(VK_SHIFT as i32) < 0 && self.live_table() {
                if msg.lParam & (1 << 30) == 0 {
                    self.command(if key == VK_B {
                        columns::MEMORY
                    } else {
                        columns::NEWEST
                    });
                }
                return true;
            }
            if key == VK_R && GetKeyState(VK_SHIFT as i32) >= 0 && self.nav_page().is_some() {
                if msg.lParam & (1 << 30) == 0 {
                    PostMessageW(self.h, WM_COMMAND, RUN_TASK, 0);
                }
                return true;
            }
            if let (Some(active), Some(cmd)) = (
                self.nav_page(),
                navigation::shortcut(key, GetKeyState(VK_SHIFT as i32) < 0),
            ) {
                if msg.lParam & (1 << 30) == 0 {
                    let current = navigation::ITEMS[active - NAV_FIRST].2;
                    if cmd == MONITOR && self.system_history().is_some() {
                        self.leave_watch();
                    } else if current == cmd && cmd != TRAFFIC {
                        self.command(BACK);
                    } else {
                        self.open_destination(cmd);
                    }
                }
                return true;
            }
        }
        if ctrl && key == VK_D {
            self.command(THEME);
        } else if self.family().is_some() && key != VK_F6 {
            if ctrl && key == VK_T && GetKeyState(VK_SHIFT as i32) < 0 {
                if msg.lParam & (1 << 30) == 0 {
                    self.close_panel();
                }
                return true;
            }
            if msg.lParam & (1 << 30) != 0 && matches!(key, VK_ESCAPE | VK_RETURN | VK_F5) {
                return true;
            }
            return self.family_key(key);
        } else if self.threads().is_some() {
            if msg.lParam & (1 << 30) != 0 && matches!(key, VK_ESCAPE | VK_F5 | VK_W) {
                return true;
            }
            if ctrl && key == VK_W {
                self.close_panel();
                return true;
            }
            return self.thread_key(key);
        } else if key == VK_F6 && self.nav_page().is_some() {
            if msg.lParam & (1 << 30) == 0 {
                PostMessageW(self.h, WM_COMMAND, NAV, 0);
            }
        } else if ctrl
            && key == VK_P
            && GetKeyState(VK_SHIFT as i32) >= 0
            && self.live_table()
            && focus == self.list
        {
            if msg.lParam & (1 << 30) == 0 {
                self.command(PIN);
            }
        } else if ctrl && key == VK_W && self.live_table() {
            if msg.lParam & (1 << 30) == 0 {
                self.command(if GetKeyState(VK_SHIFT as i32) < 0 {
                    MANAGE_WINDOWS
                } else {
                    THREADS
                });
            }
        } else if self.windows().is_some() {
            if msg.lParam & (1 << 30) != 0
                && (matches!(key, VK_RETURN | VK_ESCAPE | VK_F5) || (ctrl && key == VK_T))
            {
                return true;
            }
            return self.window_key(key, ctrl, focus);
        } else if self.app_history().is_some() {
            if msg.lParam & (1 << 30) != 0 && matches!(key, VK_RETURN | VK_ESCAPE | VK_F5) {
                return true;
            }
            return self.history_key(key, ctrl);
        } else if self.users().is_some() {
            if msg.lParam & (1 << 30) != 0 && matches!(key, VK_RETURN | VK_F5) {
                return true;
            }
            return self.users_key(key);
        } else if self.image_info().is_some() {
            if self.command_edit() == Some(focus) {
                if ctrl && key == VK_A {
                    send(focus, EM_SETSEL, 0, -1);
                    return true;
                }
                if !matches!(key, VK_ESCAPE | VK_F5)
                    && !(ctrl && matches!(key, VK_J | VK_L | VK_1 | VK_2))
                {
                    return false;
                }
            }
            if msg.lParam & (1 << 30) != 0 {
                return true;
            }
            match key {
                VK_ESCAPE => self.close_panel(),
                VK_F5 => self.image_action(PERF_REFRESH),
                VK_1 if ctrl => self.image_action(FILE_DETAILS),
                VK_2 if ctrl => self.image_action(FILE_SECURITY),
                VK_J if ctrl => self.image_action(COMMAND_LINE),
                VK_C if ctrl
                    && GetKeyState(VK_SHIFT as i32) < 0
                    && self.command_edit().is_none() =>
                {
                    self.image_action(COPY_HASH)
                }
                VK_C if ctrl && self.command_edit().is_none() => self.image_action(COPY),
                VK_L if ctrl => self.image_action(LOCATION),
                _ => return false,
            }
        } else if self.live_table() && key == VK_RETURN && GetKeyState(VK_MENU as i32) < 0 {
            if msg.lParam & (1 << 30) == 0 {
                self.command(IMAGE_INFO);
            }
        } else if self.gpu().is_some() || self.scheduling().is_some() {
            if msg.lParam & (1 << 30) != 0 && !matches!(key, VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN) {
                return true;
            }
            return self.performance_key(key, ctrl);
        } else if ctrl && GetKeyState(VK_SHIFT as i32) < 0 && key == VK_P && self.live_table() {
            if msg.lParam & (1 << 30) == 0 {
                self.command(SCHEDULING);
            }
        } else if self.catalog().is_some() {
            if msg.lParam & (1 << 30) != 0
                && ((ctrl && matches!(key, VK_B | VK_S)) || key == VK_RETURN)
            {
                return true;
            }
            return self.catalog_key(key, ctrl);
        } else if ctrl && key == VK_A && GetKeyState(VK_SHIFT as i32) < 0 && self.live_table() {
            if msg.lParam & (1 << 30) == 0 {
                PostMessageW(self.h, WM_COMMAND, ALERTS, 0);
            }
        } else if ctrl && key == VK_L && GetKeyState(VK_SHIFT as i32) < 0 && self.live_table() {
            if msg.lParam & (1 << 30) == 0 {
                PostMessageW(self.h, WM_COMMAND, columns::CHOOSE, 0);
            }
        } else if ctrl && key == VK_O && self.can_pick_file() {
            if msg.lParam & (1 << 30) == 0 {
                PostMessageW(self.h, WM_COMMAND, FILE_PICK, 0);
            }
        } else if self.network().is_some() {
            if (key == VK_SPACE || (ctrl && key == VK_N)) && msg.lParam & (1 << 30) != 0 {
                return true;
            }
            return self.network_key(key, ctrl);
        } else if ctrl && key == VK_N && self.live_table() {
            if msg.lParam & (1 << 30) == 0 {
                self.command(NETWORK);
            }
        } else if self.file_lookup().is_some() {
            return self.file_key(key);
        } else if self.panel.is_some() {
            return self.spike_key(key);
        } else if self.review.is_some() && key == VK_ESCAPE {
            if self.query().is_empty() {
                self.close_exits();
            } else {
                self.command(CLEAR);
            }
        } else if self.review.is_some() && ctrl && key == VK_C && focus == self.list {
            self.copy_exit(GetKeyState(VK_SHIFT as i32) < 0);
        } else if ctrl
            && key == VK_U
            && GetKeyState(VK_SHIFT as i32) < 0
            && self.system_history().is_some()
        {
            if msg.lParam & (1 << 30) == 0 {
                self.command(MEMORY_VIEW);
            }
        } else if ctrl && key == VK_G && self.system_history().is_some() {
            if msg.lParam & (1 << 30) == 0 {
                self.command(PROCESSORS);
            }
        } else if ctrl
            && key == VK_M
            && GetKeyState(VK_SHIFT as i32) < 0
            && self.system_history().is_some()
        {
            if msg.lParam & (1 << 30) == 0 {
                self.command(TRAFFIC);
            }
        } else if let Some(monitor) = &self.watch {
            let toggle = ctrl && key == VK_M && matches!(monitor.target, focus::Target::System(_));
            let grid = self.system_history().and_then(|s| s.processors.as_ref());
            if (key == VK_ESCAPE && grid.is_some_and(|g| g.expanded))
                || (key == VK_RETURN
                    && !ctrl
                    && grid.is_some()
                    && (focus == self.h || focus == self.c(BACK)))
            {
                if msg.lParam & (1 << 30) == 0 {
                    self.command(EXPAND_CPU);
                }
            } else if key == VK_ESCAPE || toggle {
                self.leave_watch();
            } else if key == VK_F5 {
                if msg.lParam & (1 << 30) == 0 {
                    self.refresh_monitor();
                }
            } else if key == VK_SPACE
                && !ctrl
                && self
                    .system_history()
                    .is_some_and(|s| s.processors.is_some())
                && (focus == self.h || focus == self.c(BACK))
            {
                if msg.lParam & (1 << 30) == 0 {
                    self.command(GROUP_CORES);
                }
            } else if !ctrl
                && matches!(key, VK_A | VK_D)
                && self.system_history().is_some_and(|s| s.traffic.is_some())
            {
                if msg.lParam & (1 << 30) == 0 {
                    PostMessageW(
                        self.h,
                        WM_COMMAND,
                        menu::devices::command(usize::from(key == VK_A)),
                        0,
                    );
                }
            } else if !ctrl
                && matches!(key, VK_UP | VK_DOWN | VK_END | VK_1..=VK_4)
                && self.system_history().is_some_and(|s| s.traffic.is_some())
            {
                if let Some(charts) = self.traffic_mut() {
                    match key {
                        VK_END => charts.marker = None,
                        VK_UP | VK_DOWN => charts.seek(key == VK_DOWN),
                        _ => {
                            let n = (key - VK_1) as usize;
                            if let Some((at, _)) = charts.peak(n / 2, n % 2) {
                                charts.marker = Some(at);
                            }
                        }
                    }
                    InvalidateRect(self.h, null(), 0);
                }
            } else if matches!(key, VK_UP | VK_DOWN | VK_END) && grid.is_some_and(|g| g.expanded) {
                if let Some(charts) = self.processor_charts_mut() {
                    if key == VK_END {
                        charts.marker = None;
                    } else {
                        charts.seek(key == VK_DOWN);
                    }
                    InvalidateRect(self.h, null(), 0);
                }
            } else if matches!(key, VK_LEFT | VK_RIGHT | VK_HOME) {
                let Some(charts) = self.processor_charts_mut() else {
                    return false;
                };
                if key == VK_HOME {
                    charts.select_tile(None);
                } else {
                    charts.step(key == VK_RIGHT);
                }
                InvalidateRect(self.h, null(), 0);
            } else {
                return false;
            }
        } else if !ctrl && key == VK_PAUSE && msg.message == WM_KEYDOWN {
            if msg.lParam & (1 << 30) == 0 {
                let rate = if self.pace == Pace::Graphs {
                    self.resume_rate
                } else {
                    4
                };
                send(self.c(RATE), CB_SETCURSEL, rate, 0);
                self.command(RATE);
            }
        } else if !ctrl && key == VK_F3 && msg.message == WM_KEYDOWN {
            if self.query().is_empty() {
                SetFocus(self.edit);
                send(self.edit, EM_SETSEL, 0, -1);
            } else if let Some(pos) = crate::model::next_match(
                self.table_len(),
                self.table_position(),
                GetKeyState(VK_SHIFT as i32) < 0,
                |i| self.review.is_some() || self.view.is_match(i),
            ) {
                self.focus_result(pos);
            } else if self.table_len() > 0 {
                self.note("Expand a branch to see its matches.");
                InvalidateRect(self.h, null(), 0);
            }
        } else if ctrl && key == VK_K {
            if msg.lParam & (1 << 30) == 0 {
                PostMessageW(self.h, WM_COMMAND, FILTERS, 0);
            }
        } else if self.review.is_some()
            && focus == self.list
            && !ctrl
            && matches!(key, VK_DELETE | VK_RETURN)
        {
            return true;
        } else if ctrl && key == VK_T && focus == self.list && self.active().is_some() {
            if GetKeyState(VK_SHIFT as i32) < 0 {
                if msg.lParam & (1 << 30) == 0 {
                    self.command(FAMILY);
                }
            } else {
                self.command(SHOW_TREE);
            }
        } else if ctrl && key == VK_UP && focus == self.list && self.active().is_some() {
            self.command(PARENT);
        } else if ctrl && key == VK_RETURN && GetKeyState(VK_SHIFT as i32) < 0 && self.live_table()
        {
            if msg.lParam & (1 << 30) == 0 {
                self.command(WATCH_PINS);
            }
        } else if ctrl && key == VK_RETURN && focus == self.list {
            self.command(WATCH);
        } else if ctrl && key == VK_TAB {
            let index = match self.view.mode {
                Mode::List => 0,
                Mode::Tree => 1,
                Mode::Apps => 2,
            };
            let step = if GetKeyState(VK_SHIFT as i32) < 0 {
                2
            } else {
                1
            };
            self.command(LIST + (index + step) % 3);
        } else if focus == self.list
            && self.review.is_none()
            && self.view.mode != Mode::List
            && matches!(key, VK_LEFT | VK_RIGHT | VK_SPACE | VK_RETURN)
        {
            let Some(i) = self.selected_position() else {
                return true;
            };
            let branch = self.view.branch(i);
            if key == VK_RETURN && self.view.row(i).is_some() {
                self.command(DETAILS);
            } else if branch.is_some_and(|open| match key {
                VK_LEFT => open,
                VK_RIGHT => !open,
                _ => true,
            }) {
                self.rebuild(Update::Toggle(i));
            } else {
                let to = if key == VK_LEFT {
                    self.view.parent_position(i)
                } else if key == VK_RIGHT && self.view.parent_position(i + 1) == Some(i) {
                    Some(i + 1)
                } else {
                    None
                };
                if let Some(to) = to {
                    self.select(Some(to));
                    send(self.list, LVM_ENSUREVISIBLE, to, 0);
                    self.sync();
                }
            }
        } else if key == VK_F5 {
            if msg.lParam & (1 << 30) == 0 {
                self.command(REFRESH_NOW);
            }
        } else if ctrl && (VK_1..=VK_6).contains(&key) {
            self.sort_by((key - VK_1) as usize);
        } else if (ctrl || msg.message == WM_SYSKEYDOWN) && key == VK_F {
            SetFocus(self.edit);
            send(self.edit, EM_SETSEL, 0, -1);
        } else if key == VK_ESCAPE {
            self.command(CLEAR);
        } else if ctrl && key == VK_A && focus == self.edit {
            send(self.edit, EM_SETSEL, 0, -1);
        } else if (key == VK_DOWN || key == VK_RETURN) && focus == self.edit {
            let first = if self.review.is_some() {
                (self.table_len() > 0).then_some(0)
            } else {
                self.view.first_match()
            };
            if let Some(pos) = first {
                self.focus_result(pos);
            } else if key == VK_RETURN
                && msg.lParam & (1 << 30) == 0
                && self.live_table()
                && self.view.filter_kind == crate::model::FilterKind::Comparison
                && !self.live_columns.comparing()
            {
                self.command(columns::MEMORY);
            }
        } else if key == VK_RETURN && focus == self.list && self.active().is_some() {
            self.command(DETAILS);
        } else if key == VK_DELETE && focus == self.list {
            PostMessageW(self.h, WM_COMMAND, END, 0);
        } else if ctrl && key == VK_L && focus == self.list {
            self.command(LOCATION);
        } else if ctrl && key == VK_C && focus == self.list {
            self.command(if GetKeyState(VK_SHIFT as i32) < 0 {
                COPY_PID
            } else {
                COPY
            });
        } else {
            return false;
        }
        true
    }
}

impl Drop for App {
    fn drop(&mut self) {
        unsafe {
            if self.images != 0 {
                ImageList_Destroy(self.images);
            }
            for f in self.fonts {
                DeleteObject(f);
            }
        }
    }
}

// All UI state lives on the owning thread. Native controls may synchronously
// notify during layout or selection changes. Ignore those nested notifications
// and explicitly resynchronize after programmatic changes.
unsafe extern "system" fn window(h: HWND, m: u32, w: usize, l: isize) -> isize {
    #[cfg(feature = "startup-trace")]
    if m == crate::startup::STALL_STATUS {
        return crate::startup::stall_status();
    }
    #[cfg(feature = "startup-trace")]
    if m == crate::startup::SEARCH_CAPTURED {
        return crate::startup::search_captured();
    }
    if m == WM_COMMAND
        && w == NAV
        && APP.with(|slot| {
            slot.try_borrow().is_ok_and(|s| {
                s.as_ref()
                    .is_some_and(|a| a.nav_page().is_some() && !a.nav_fits())
            })
        })
    {
        menu::navigation(h);
        return 0;
    }
    if m == WM_COMMAND && w == ALERTS {
        menu::alerts(h);
        return 0;
    }
    if m == WM_COMMAND && w == columns::CHOOSE {
        menu::columns_menu(h, l);
        return 0;
    }
    if m == WM_COMMAND && w == EXPORT {
        export::choose(h);
        return 0;
    }
    if m == export::SAVED {
        export::complete(h);
        return 0;
    }
    if m == WM_COMMAND && w == END_TREE {
        tree::review(h);
        return 0;
    }
    if m == WM_COMMAND && w == RUN_TASK {
        launch::show(h);
        return 0;
    }
    if m == WM_COMMAND && w == FILE_PICK {
        files::pick(h);
        return 0;
    }
    if m == WM_COMMAND && w == FILTERS {
        menu::filters(h);
        return 0;
    }
    if m == WM_COMMAND && w == CLOSE_WINDOW {
        window_list::confirm_close(h);
        return 0;
    }
    if m == WM_COMMAND && matches!(w, menu::devices::DISK | menu::devices::NETWORK) {
        menu::devices::show(h, None, usize::from(w == menu::devices::NETWORK));
        return 0;
    }
    if m == WM_COMMAND && w == menu::leaders::OPEN {
        menu::leaders::show(h, None);
        return 0;
    }
    if m == WM_COMMAND && w == OPTIONS {
        menu::options(h, None);
        return 0;
    }
    if m == WM_COMMAND && w == ACTIONS {
        menu::show(h, l as HWND, -1);
        return 0;
    }
    if m == WM_CONTEXTMENU
        && w as HWND == h
        && l != -1
        && APP.with(|slot| {
            slot.try_borrow()
                .is_ok_and(|state| state.as_ref().is_some_and(|a| a.system_history().is_some()))
        })
    {
        let point = POINT {
            x: l as i16 as i32,
            y: (l >> 16) as i16 as i32,
        };
        let mut pt = point;
        if ScreenToClient(h, &mut pt) != 0 {
            if let Some(group) = APP.with(|slot| {
                let mut local = pt;
                let state = slot.try_borrow().ok()?;
                let a = state.as_ref()?;
                if !a.page_point(&mut local) {
                    return None;
                }
                a.traffic_device_at(local, false)
            }) {
                menu::devices::show(h, Some(point), group);
                return 0;
            }
            APP.with(|slot| {
                let mut state = slot.borrow_mut();
                let a = state.as_mut()?;
                if a.page_point(&mut pt) {
                    let i = a.processor_at(pt)?;
                    a.processor_charts_mut()?.select_tile(Some(i));
                    InvalidateRect(h, null(), 0);
                }
                Some(())
            });
        }
        menu::options(h, Some(point));
        return 0;
    }
    if m == WM_CONTEXTMENU && w as HWND == h {
        if l != -1 && menu::leaders::show(h, Some(l)) {
            return 0;
        }
        let at = APP.with(|s| s.try_borrow_mut().ok()?.as_mut()?.window_context(l));
        if let Some(point) = at {
            menu::options(h, Some(point));
            return 0;
        }
    }
    if m == WM_CONTEXTMENU && menu::show(h, w as HWND, l) {
        return 0;
    }
    if matches!(m, tray::EVENT | tray::HIDE | tray::FALLBACK) {
        tray::handle(h, m, l);
        return 0;
    }
    if m == WM_DESTROY {
        APP.with(|slot| {
            if let Ok(mut state) = slot.try_borrow_mut() {
                if let Some(app) = state.as_mut() {
                    app.tray = None;
                }
            }
        });
        WTSUnRegisterSessionNotification(h);
        PostQuitMessage(0);
        return 0;
    }
    if m == WM_CLOSE {
        DestroyWindow(h);
        return 0;
    }
    if m == WM_COMMAND && matches!(w, END | SUSPEND) {
        let suspend = w == SUSPEND;
        let question = APP.with(|slot| {
            let state = slot.try_borrow().ok()?;
            let a = state.as_ref()?;
            if !a.live_table() || a.stale() || a.busy {
                return None;
            }
            let key = a.active()?;
            let row = a.view.row(a.view.locate(key)?)?;
            if !row.actionable() || (suspend && a.suspended(key)) { return None; }
            let prompt = if suspend {
                format!("Suspend {} (PID {})?\n\nThis can freeze related apps or interrupt work. Resume from the process menu or close Pulse to release all suspensions.",row.name,key.pid)
            } else {
                format!("End {} (PID {})?\n\nStarted {}. Unsaved work may be lost.",
                    row.name, key.pid, actions::started(key.born))
            };
            Some((key,prompt))
        });
        if let Some((key, prompt)) = question {
            if MessageBoxW(
                h,
                wide(&prompt).as_ptr(),
                if suspend {
                    w!("Suspend process — Pulse")
                } else {
                    w!("End process — Pulse")
                },
                MB_YESNO | MB_ICONWARNING | MB_DEFBUTTON2,
            ) == IDYES
            {
                APP.with(|slot| {
                    if let Some(a) = slot.borrow_mut().as_mut() {
                        if a.live_table() && a.active() == Some(key) && !a.stale() && !a.busy {
                            if suspend {
                                if !a.suspended(key) {
                                    a.busy = true;
                                    a.note("Suspending process…");
                                    a.workers.request(Request::Suspend(key));
                                    a.sync();
                                }
                            } else {
                                a.command(END)
                            }
                        } else {
                            a.note("Selection changed. No action taken.");
                        }
                    }
                });
            }
        }
        return 0;
    }
    let result = APP.with(|slot| {
        let mut state = slot.try_borrow_mut().ok()?;
        let app = state.as_mut()?;
        app.message(m, w, l)
    });
    // layout() has already invalidated the parent and children. Flush that
    // paint now, after releasing APP, before another resize can move the old
    // pixels again. Sampling and ordinary input still use queued painting.
    if result.is_some() && (m == WM_DPICHANGED || (m == WM_SIZE && w != SIZE_MINIMIZED as usize)) {
        RedrawWindow(h, null(), null_mut(), RDW_ALLCHILDREN | RDW_UPDATENOW);
    }
    result.unwrap_or_else(|| DefWindowProcW(h, m, w, l))
}

// Match the single-line search edit's UTF-16 limit. Never silently
// truncate a compound expression or accept a second command as a query.
fn launch_search(mut args: impl Iterator<Item = std::ffi::OsString>) -> Option<String> {
    let query = args.next()?.into_string().ok()?;
    (args.next().is_none()
        && !query.trim().is_empty()
        && !query.chars().any(char::is_control)
        && query.encode_utf16().count() <= 512)
        .then_some(query)
}

#[test]
fn launch_filter_is_one_complete_edit_value() {
    let parse = |values: &[&str]| launch_search(values.iter().map(std::ffi::OsString::from));
    assert_eq!(parse(&["cpu>1% name"]), Some("cpu>1% name".into()));
    assert_eq!(parse(&["应用.exe"]), Some("应用.exe".into()));
    assert!(parse(&[]).is_none());
    assert!(parse(&["   "]).is_none());
    assert!(parse(&["pid:12", "cpu>1%"]).is_none());
    assert!(parse(&["abc\r\ndef"]).is_none());
    assert!(parse(&["🎨".repeat(256).as_str()]).is_some());
    assert!(parse(&["🎨".repeat(257).as_str()]).is_none());
}

pub unsafe fn run() {
    let mut args = std::env::args_os().skip(1);
    let mode = args.next();
    let search = if mode.as_ref().is_some_and(|s| s == "--search") {
        let Some(query) = launch_search(args.by_ref()) else {
            MessageBoxW(null_mut(), w!("Use --search with one quoted filter of up to 512 characters.\n\nExample: Pulse.exe --search \"cpu>5%\""), w!("Pulse"), MB_ICONINFORMATION);
            return;
        };
        Some(query)
    } else {
        None
    };
    let watch_ids = if mode.as_ref().is_some_and(|s| s == "--watch") {
        let Some(ids) = crate::watch::group::parse(args.by_ref()) else {
            MessageBoxW(null_mut(),w!("Use --watch followed by 1 to 8 different process IDs.\n\nExample: Pulse.exe --watch 1234 5678"),w!("Pulse"),MB_ICONINFORMATION);
            return;
        };
        Some(ids)
    } else {
        None
    };
    let grid = mode.as_ref().is_some_and(|s| s == "--processors");
    let traffic = mode.as_ref().is_some_and(|s| s == "--throughput");
    let memory = mode.as_ref().is_some_and(|s| s == "--memory");
    let monitor = memory || grid || traffic || mode.as_ref().is_some_and(|s| s == "--monitor");
    let file = mode.filter(|s| s == "--file").and_then(|_| args.next());
    checkpoint!("arguments");
    // Let the first scan overlap common controls and top-level window creation.
    let workers = Workers::start((!monitor && watch_ids.is_none()).then_some(Pace::Auto));
    checkpoint!("workers");
    let init = INITCOMMONCONTROLSEX {
        dwSize: size_of::<INITCOMMONCONTROLSEX>() as u32,
        dwICC: ICC_LISTVIEW_CLASSES | ICC_STANDARD_CLASSES,
    };
    InitCommonControlsEx(&init);
    checkpoint!("common");
    let instance = GetModuleHandleW(null());
    let class = w!("Pulse.TaskManager.Window");
    let wc = WNDCLASSW {
        style: CS_DBLCLKS,
        lpfnWndProc: Some(window),
        hInstance: instance,
        hIcon: LoadIconW(instance, 101usize as *const u16),
        hCursor: LoadCursorW(null_mut(), IDC_ARROW),
        lpszClassName: class,
        ..Default::default()
    };
    RegisterClassW(&wc);
    let dpi = GetDpiForSystem() as i32;
    // Set drop support at creation. DragAcceptFiles would load shell32
    // before first paint even for sessions that never receive a file.
    checkpoint!("registered");
    let h = CreateWindowExW(
        WS_EX_CONTROLPARENT | WS_EX_ACCEPTFILES,
        class,
        w!("Pulse — Task Manager"),
        WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
        CW_USEDEFAULT,
        CW_USEDEFAULT,
        (980 * dpi / 96).min(GetSystemMetrics(SM_CXSCREEN) - 24),
        (732 * dpi / 96).min(GetSystemMetrics(SM_CYSCREEN) - 64),
        null_mut(),
        null_mut(),
        instance,
        null(),
    );
    if h.is_null() {
        MessageBoxW(
            null_mut(),
            w!("Windows could not open the process list."),
            w!("Pulse"),
            MB_ICONERROR,
        );
        return;
    }
    checkpoint!("window");
    let mut app = App::new(h, workers);
    if let Some(ids) = watch_ids {
        app.start_watchlist(
            ids.into_iter()
                .map(crate::watch::group::Track::bind)
                .collect(),
        );
        if app.watch.is_none() {
            app.schedule();
        }
    } else if monitor {
        app.system_page(if memory {
            MEMORY_VIEW
        } else if traffic {
            TRAFFIC
        } else if grid {
            PROCESSORS
        } else {
            MONITOR
        });
        if app.watch.is_none() {
            app.schedule();
        }
    }
    if let Some(query) = &search {
        // Initialize before attaching APP and consuming the pending snapshot.
        // The edit remains authoritative if the user types during collection.
        SetWindowTextW(app.edit, wide(query).as_ptr());
        app.read_search();
    }
    if let Some(path) = file {
        app.open_file(path.into());
    }
    checkpoint!("layout");
    let focus = if app.watch.is_some() || app.panel.is_some() {
        app.c(BACK)
    } else {
        app.edit
    };
    if WTSRegisterSessionNotification(h, NOTIFY_FOR_THIS_SESSION) != 0 {
        let _ = app.workers.control.send(Control::ReadSession);
    }
    APP.with(|slot| *slot.borrow_mut() = Some(app));
    checkpoint!("session");
    SetTimer(h, 1, 1000, None);
    // Consume any snapshot already produced while the controls were being
    // built. Never wait for the scan. A later result posts its own SAMPLE,
    // and an earlier queued notification simply finds an empty slot.
    send(h, SAMPLE, 0, 0);
    checkpoint!("ready");
    ShowWindow(h, SW_SHOWNORMAL);
    checkpoint!("show");
    SetFocus(focus);
    if let Some(query) = search {
        send(focus, EM_SETSEL, query.encode_utf16().count(), -1);
    }
    UpdateWindow(h);
    checkpoint!("update");
    APP.with(|slot| {
        if let Some(app) = slot.borrow_mut().as_mut() {
            app.install_tips();
        }
    });
    checkpoint!("tips");
    let mut msg = MSG::default();
    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
        if matches!(
            msg.message,
            WM_KEYDOWN
                | WM_SYSKEYDOWN
                | WM_LBUTTONDOWN
                | WM_LBUTTONDBLCLK
                | WM_RBUTTONDOWN
                | WM_MOUSEWHEEL
                | WM_MOUSEHWHEEL
                | WM_NCLBUTTONDOWN
        ) {
            APP.with(|s| s.borrow_mut().as_mut().unwrap().interaction());
        }
        // The confirmation pumps messages. Never hold a mutable App borrow across it.
        if msg.message == WM_KEYDOWN
            && msg.wParam == VK_W as usize
            && GetKeyState(VK_CONTROL as i32) < 0
            && GetKeyState(VK_SHIFT as i32) >= 0
            && APP.with(|s| {
                s.borrow()
                    .as_ref()
                    .is_some_and(|app| app.windows().is_some())
            })
        {
            if msg.lParam & (1 << 30) == 0 {
                window_list::confirm_close(h);
            }
            continue;
        }
        if (msg.message == WM_KEYDOWN || msg.message == WM_SYSKEYDOWN)
            && APP.with(|s| s.borrow_mut().as_mut().unwrap().key(&msg))
        {
            continue;
        }
        if IsDialogMessageW(h, &msg) == 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);
        }
    }
    // Finish any user-requested write even if the window closes immediately after Save.
    let pending = APP.with(|slot| {
        slot.borrow_mut()
            .take()
            .and_then(|mut app| app.export.take())
    });
    if let Some(job) = pending {
        let _ = job.join();
    }
}
