use super::*;
pub(super) mod devices;
pub(super) mod leaders;
use windows_sys::Win32::System::{DataExchange::*, Memory::*, Ole::CF_UNICODETEXT};

unsafe fn copy_text(owner: HWND, value: &str) -> bool {
    let value = wide(value);
    let data = GlobalAlloc(GMEM_MOVEABLE, value.len() * size_of::<u16>());
    if data.is_null() {
        return false;
    }
    let dst = GlobalLock(data);
    if dst.is_null() {
        GlobalFree(data);
        return false;
    }
    std::ptr::copy_nonoverlapping(value.as_ptr(), dst.cast(), value.len());
    GlobalUnlock(data);
    let mut copied = false;
    if OpenClipboard(owner) != 0 {
        copied = EmptyClipboard() != 0 && !SetClipboardData(CF_UNICODETEXT.into(), data).is_null();
        CloseClipboard();
    }
    // The clipboard takes ownership only on a successful transfer.
    if !copied {
        GlobalFree(data);
    }
    copied
}

// Keep the native HMENU, captions, check states, keyboard navigation and
// dismissal behavior. Only the item surfaces need custom colors.
pub(super) struct Appearance {
    items: Vec<Caption>,
}

// Keep UTF-16 captions in the form GDI consumes. A menu position is local to
// its HMENU. Owner-draw itemData indexes this single, short-lived caption list.
struct Caption {
    menu: HMENU,
    child: HMENU,
    pos: u32,
    text: [u16; 96],
    len: usize,
    split: usize,
    key: Option<char>,
    width: i32,
}
impl Appearance {
    unsafe fn prepare(&mut self, menu: HMENU) {
        let start = self.items.len();
        let count = GetMenuItemCount(menu).max(0) as u32;
        let mut width = match GetMenuItemID(menu, 0) as usize {
            FIRST_PRESET => 278,
            leaders::HEADER => 424,
            devices::ALL => 350,
            _ => 178,
        };
        self.items.reserve(count as usize);
        for pos in 0..count {
            let mut text = [0u16; 96];
            let mut info = MENUITEMINFOW {
                cbSize: size_of::<MENUITEMINFOW>() as u32,
                fMask: MIIM_FTYPE | MIIM_STRING | MIIM_SUBMENU,
                dwTypeData: text.as_mut_ptr(),
                cch: text.len() as u32,
                ..Default::default()
            };
            if GetMenuItemInfoW(menu, pos, 1, &mut info) == 0 {
                continue;
            }
            let len = if info.fType & MFT_SEPARATOR != 0 {
                0
            } else {
                (info.cch as usize).min(text.len() - 1)
            };
            let name = &text[..len];
            let split = name.iter().position(|&c| c == 9).unwrap_or(len);
            if split < len {
                width = width.max(246);
            }
            let key = name
                .windows(2)
                .find(|p| p[0] == b'&' as u16)
                .and_then(|p| char::from_u32(p[1] as u32));
            info.fMask = MIIM_FTYPE | MIIM_DATA;
            info.fType |= MFT_OWNERDRAW;
            info.dwItemData = self.items.len() + 1;
            if SetMenuItemInfoW(menu, pos, 1, &info) != 0 {
                self.items.push(Caption {
                    menu,
                    child: info.hSubMenu,
                    pos,
                    text,
                    len,
                    split,
                    key,
                    width,
                });
            }
        }
        let end = self.items.len();
        for index in start..end {
            self.items[index].width = width;
            let child = self.items[index].child;
            if !child.is_null() {
                self.prepare(child);
            }
        }
    }
}

pub(super) unsafe fn track(h: HWND, menu: HMENU, at: POINT, align: u32) -> usize {
    let mut brush = null_mut();
    APP.with(|slot| {
        let mut state = slot.borrow_mut();
        let Some(app) = state.as_mut() else { return };
        if app.theme.contrast || app.active_menu.is_some() {
            return;
        }
        brush = CreateSolidBrush(app.theme.panel);
        if brush.is_null() {
            return;
        }
        let info = MENUINFO {
            cbSize: size_of::<MENUINFO>() as u32,
            fMask: MIM_BACKGROUND | MIM_APPLYTOSUBMENUS,
            hbrBack: brush,
            ..Default::default()
        };
        SetMenuInfo(menu, &info);
        let mut appearance = Appearance { items: Vec::new() };
        appearance.prepare(menu);
        app.active_menu = Some(appearance);
    });
    let cmd = TrackPopupMenuEx(
        menu,
        TPM_RETURNCMD | TPM_NONOTIFY | align,
        at.x,
        at.y,
        h,
        null(),
    ) as usize;
    if !brush.is_null() {
        APP.with(|slot| {
            if let Some(app) = slot.borrow_mut().as_mut() {
                app.active_menu = None;
            }
        });
        let info = MENUINFO {
            cbSize: size_of::<MENUINFO>() as u32,
            fMask: MIM_BACKGROUND | MIM_APPLYTOSUBMENUS,
            ..Default::default()
        };
        SetMenuInfo(menu, &info);
        DeleteObject(brush);
    }
    cmd
}

impl App {
    pub(super) unsafe fn menu_message(&self, msg: u32, w: usize, l: isize) -> Option<isize> {
        let menu = self.active_menu.as_ref()?;
        let find = |data: usize| menu.items.get(data.wrapping_sub(1));
        match msg {
            WM_MEASUREITEM if l != 0 => {
                let item = &mut *(l as *mut MEASUREITEMSTRUCT);
                if item.CtlType != ODT_MENU {
                    return None;
                }
                let caption = find(item.itemData)?;
                item.itemWidth = self.px(caption.width) as u32;
                item.itemHeight = self.px(if caption.len == 0 { 9 } else { 32 }) as u32;
                Some(1)
            }
            WM_DRAWITEM if l != 0 => {
                let item = &*(l as *const DRAWITEMSTRUCT);
                if item.CtlType != ODT_MENU {
                    return None;
                }
                let c = find(item.itemData)?;
                if item.hwndItem != c.menu {
                    return None;
                }
                let keys = c.text.get(c.split + 1..c.len).unwrap_or_default();
                self.draw_menu_item(item, &c.text[..c.split], keys, !c.child.is_null());
                Some(1)
            }
            WM_MENUCHAR => {
                let handle = l as HMENU;
                let key = char::from_u32(w as u16 as u32)?;
                let c = menu.items.iter().find(|c| {
                    c.menu == handle
                        && c.key.is_some_and(|k| k.eq_ignore_ascii_case(&key))
                        && GetMenuState(handle, c.pos, MF_BYPOSITION) & (MF_GRAYED | MF_DISABLED)
                            == 0
                })?;
                Some(((MNC_EXECUTE << 16) | c.pos) as isize)
            }
            _ => None,
        }
    }
}

// The parent owns attached popups. On allocation failure keep the actions
// available in the parent and let DestroyMenu free the whole tree once.
unsafe fn submenu(menu: HMENU, title: *const u16) -> HMENU {
    let child = CreatePopupMenu();
    if child.is_null() {
        return menu;
    }
    if AppendMenuW(menu, MF_POPUP, child as usize, title) == 0 {
        DestroyMenu(child);
        return menu;
    }
    child
}

struct Popup {
    menu: HMENU,
    point: POINT,
    target: Identity,
    parent: Option<Key>,
}
impl Drop for Popup {
    fn drop(&mut self) {
        unsafe {
            DestroyMenu(self.menu);
        }
    }
}
unsafe fn action_item(menu: HMENU, id: usize, label: *const u16, enabled: bool) {
    AppendMenuW(menu, if enabled { MF_STRING } else { MF_GRAYED }, id, label);
}

impl App {
    pub(super) unsafe fn is_topmost(&self) -> bool {
        GetWindowLongW(self.h, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0
    }

    pub(super) unsafe fn copy(&mut self, value: &str, message: &str) {
        self.note(if copy_text(self.h, value) {
            message
        } else {
            "Clipboard unavailable."
        });
    }

    unsafe fn popup(&mut self, coords: isize) -> Option<Popup> {
        if self.watch.is_some() || self.review.is_some() {
            return None;
        }
        let mut point = POINT::default();
        let index = if coords == -1 {
            let index = self.selected_position()?;
            send(self.list, LVM_ENSUREVISIBLE, index, 0);
            let mut r = RECT::default();
            if send(self.list, LVM_GETITEMRECT, index, ptr(&mut r)) == 0 {
                return None;
            }
            point.x = self.px(36);
            point.y = r.bottom;
            if ClientToScreen(self.list, &mut point) == 0 {
                return None;
            }
            index
        } else {
            point.x = coords as i16 as i32;
            point.y = (coords >> 16) as i16 as i32;
            let mut hit = LVHITTESTINFO {
                pt: point,
                ..Default::default()
            };
            if ScreenToClient(self.list, &mut hit.pt) == 0 {
                return None;
            }
            usize::try_from(send(self.list, LVM_SUBITEMHITTEST, 0, ptr(&mut hit))).ok()?
        };
        let target = self.view.identity(index)?;
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return None;
        }
        let popup = Popup {
            menu,
            point,
            target,
            parent: self.view.process_parent(index),
        };
        SetFocus(self.list);
        if self.selected_position() != Some(index) {
            self.select(Some(index));
        }
        self.sync();
        if let Some(row) = self.view.row(index) {
            let file = row.key.born != 0 && !self.stale() && !self.busy;
            let action = file && row.actionable();
            action_item(
                menu,
                DETAILS,
                if self.expanded {
                    w!("&Hide details\tEnter")
                } else {
                    w!("&Details\tEnter")
                },
                true,
            );
            SetMenuDefaultItem(menu, DETAILS as u32, 0);
            action_item(
                menu,
                PIN,
                if row.pinned {
                    w!("Un&pin process\tCtrl+P")
                } else {
                    w!("&Pin process\tCtrl+P")
                },
                file,
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            action_item(menu, FAMILY, w!("Famil&y usage\tCtrl+Shift+T"), file);
            action_item(menu, SHOW_TREE, w!("Show in &tree\tCtrl+T"), !self.stale());
            action_item(
                menu,
                PARENT,
                w!("Go to p&arent\tCtrl+Up"),
                popup.parent.is_some() && !self.stale(),
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            let inspect = submenu(menu, w!("&Inspect"));
            action_item(inspect, WATCH, w!("&Watch process\tCtrl+Enter"), file);
            action_item(inspect, THREADS, w!("T&hreads and waits\tCtrl+W"), file);
            action_item(inspect, NETWORK, w!("&Network\tCtrl+N"), file);
            action_item(inspect, PROCESS_GPU, w!("&GPU activity"), file);
            action_item(inspect, HOSTED_SERVICES, w!("Hosted ser&vices"), file);
            let files = submenu(menu, w!("&File and copy"));
            action_item(files, IMAGE_INFO, w!("&File information…\tAlt+Enter"), file);
            action_item(files, LOCATION, w!("Open file &location\tCtrl+L"), file);
            AppendMenuW(files, MF_SEPARATOR, 0, null());
            action_item(files, COPY, w!("Copy &path\tCtrl+C"), file);
            action_item(files, COPY_PID, w!("Copy process &ID\tCtrl+Shift+C"), true);
            let manage = submenu(menu, w!("&Manage"));
            action_item(
                manage,
                MANAGE_WINDOWS,
                w!("&Windows…\tCtrl+Shift+W"),
                action,
            );
            action_item(
                manage,
                SCHEDULING,
                w!("CPU &scheduling…\tCtrl+Shift+P"),
                action,
            );
            if self.suspended(row.key) {
                action_item(manage, RESUME, w!("&Resume process"), true);
            } else {
                action_item(manage, SUSPEND, w!("S&uspend process…"), action);
            }
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
            action_item(menu, END, w!("&End process…\tDel"), action);
            // Only offer the family action when the unfiltered snapshot has a child.
            if let Some(snap) = self.view.snap.as_ref().filter(|s| {
                s.rows
                    .iter()
                    .any(|child| crate::model::is_parent(row.key, child))
            }) {
                action_item(
                    menu,
                    END_TREE,
                    w!("End pro&cess tree…"),
                    action && !snap.fallback,
                );
            }
        } else {
            let open = self.view.branch(index)?;
            action_item(
                menu,
                EXPAND,
                if open {
                    w!("&Collapse group\tEnter")
                } else {
                    w!("E&xpand group\tEnter")
                },
                true,
            );
        }
        Some(popup)
    }
}

pub(super) unsafe fn show(h: HWND, source: HWND, coords: isize) -> bool {
    let Some((popup, align)) = APP.with(|slot| {
        let mut state = slot.try_borrow_mut().ok()?;
        let app = state.as_mut()?;
        if app.panel.is_some() {
            return None;
        }
        if !source.is_null() && source == app.c(ACTIONS) && coords == -1 {
            let mut anchor = RECT::default();
            GetWindowRect(source, &mut anchor);
            let mut popup = app.popup(-1)?;
            popup.point = POINT {
                x: anchor.right,
                y: anchor.top,
            };
            Some((popup, TPM_RIGHTALIGN | TPM_BOTTOMALIGN))
        } else if source == app.list {
            Some((app.popup(coords)?, 0))
        } else {
            None
        }
    }) else {
        return false;
    };
    // Windows pumps messages while a popup is open. Release the App borrow
    // for that entire time so sorting, filtering and sample delivery work.
    let cmd = track(h, popup.menu, popup.point, TPM_RIGHTBUTTON | align);
    if cmd == 0 {
        return true;
    }
    let confirm = APP.with(|slot| {
        let mut state = slot.borrow_mut();
        let Some(app) = state.as_mut() else {
            return false;
        };
        if app.selected_id().as_ref() != Some(&popup.target) {
            app.note("Selection changed. No action taken.");
            InvalidateRect(h, null(), 0);
        } else if cmd == PARENT
            && app
                .selected_position()
                .and_then(|i| app.view.process_parent(i))
                != popup.parent
        {
            app.note("Parent changed. No action taken.");
            InvalidateRect(h, null(), 0);
        } else if matches!(cmd, END | END_TREE | SUSPEND) {
            return true;
        } else if cmd == EXPAND {
            if let Some(i) = app.selected_position() {
                app.rebuild(Update::Toggle(i));
            }
        } else {
            app.command(cmd);
        }
        false
    });
    // Use the same confirmation and repeat identity checks as Delete.
    if confirm {
        send(h, WM_COMMAND, cmd, 0);
    }
    true
}

const FIRST_PRESET: usize = 1000;
const FIRST_COMPARISON: usize = 1100;
const FIRST_FILE: usize = 1200;
const FILE_FILTERS: [(&str, &str); 3] = [
    ("&Company", "company:"),
    ("&Description", "desc:"),
    ("Executable &path", "path:"),
];
const COMPARISONS: [(&str, &str, Option<usize>); 3] = [
    (
        "Private memory &growth",
        "privatedelta>=10MiB",
        Some(PRIVATE_CHANGE),
    ),
    ("&RAM growth", "ramdelta>=10MiB", Some(RAM_CHANGE)),
    ("New since &baseline", "is:new", None),
];
fn presets(live: bool) -> [(&'static str, &'static str); 9] {
    [
        ("Active &CPU", "cpu>=1%"),
        ("Recent &spike", "peak>=5%"),
        ("&Working set", "mem>=500MiB"),
        ("&Private memory", "private>=500MiB"),
        ("Many &threads", "threads>=50"),
        ("Many &handles", "handles>=1000"),
        ("&Not responding", "is:hung"),
        ("P&inned processes", "is:pinned"),
        if live {
            ("Started in last &5 min", "age<5m")
        } else {
            ("Age under &30 sec", "age<30s")
        },
    ]
}

pub(super) unsafe fn filters(h: HWND) {
    let Some((anchor, query, live)) = APP.with(|slot| {
        let state = slot.try_borrow().ok()?;
        let app = state.as_ref()?;
        let mut r = RECT::default();
        if app.watch.is_some() || app.panel.is_some() || GetWindowRect(app.c(FILTERS), &mut r) == 0
        {
            return None;
        }
        Some((r, app.query().to_owned(), app.live_table()))
    }) else {
        return;
    };
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }
    let presets = presets(live);
    let add_filter = |id, name: &str, rule: &str| {
        let flags = if rule.eq_ignore_ascii_case(&query) {
            MF_CHECKED
        } else {
            MF_STRING
        };
        AppendMenuW(menu, flags, id, wide(&format!("{name}\t{rule}")).as_ptr());
    };
    for (i, &(name, rule)) in presets.iter().enumerate() {
        if live || rule != "is:hung" {
            add_filter(FIRST_PRESET + i, name, rule);
        }
    }
    if live {
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        let files = submenu(menu, w!("Search &file information"));
        for (i, (name, rule)) in FILE_FILTERS.iter().enumerate() {
            AppendMenuW(
                files,
                MF_STRING,
                FIRST_FILE + i,
                wide(&format!("{name}\t{rule}")).as_ptr(),
            );
        }
        for (i, &(name, rule, _)) in COMPARISONS.iter().enumerate() {
            add_filter(FIRST_COMPARISON + i, name, rule);
        }
    }
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    AppendMenuW(
        menu,
        if query.is_empty() {
            MF_GRAYED
        } else {
            MF_STRING
        },
        CLEAR,
        wide("C&lear search\tEsc").as_ptr(),
    );
    let cmd = track(
        h,
        menu,
        POINT {
            x: anchor.left,
            y: anchor.bottom,
        },
        TPM_LEFTALIGN,
    );
    DestroyMenu(menu);
    APP.with(|slot| {
        let mut state = slot.borrow_mut();
        let Some(app) = state
            .as_mut()
            .filter(|a| a.watch.is_none() && a.panel.is_none() && live == a.live_table())
        else {
            return;
        };
        let value = match cmd {
            CLEAR => "",
            n if (FIRST_PRESET..FIRST_PRESET + presets.len()).contains(&n) => {
                presets[n - FIRST_PRESET].1
            }
            n if live && (FIRST_FILE..FIRST_FILE + FILE_FILTERS.len()).contains(&n) => {
                FILE_FILTERS[n - FIRST_FILE].1
            }
            n if live && (FIRST_COMPARISON..FIRST_COMPARISON + COMPARISONS.len()).contains(&n) => {
                let (_, rule, column) = COMPARISONS[n - FIRST_COMPARISON];
                if !app.live_columns.comparing() {
                    app.command(columns::MEMORY);
                    // A stale or missing snapshot cannot provide a baseline.
                    if !app.live_columns.comparing() {
                        return;
                    }
                    if column == Some(RAM_CHANGE) {
                        app.sort_by(RAM_CHANGE);
                    }
                } else if let Some(id) = column.filter(|&id| !app.live_columns.contains(id)) {
                    // Keep the user's existing baseline, sort and column order.
                    app.command(columns::FIRST + id);
                }
                rule
            }
            _ => return,
        };
        app.set_search(value);
    });
}

pub(super) unsafe fn alerts(h: HWND) {
    let Some((mut limits, anchor)) = APP.with(|slot| {
        let state = slot.try_borrow().ok()?;
        let app = state.as_ref()?;
        if !app.live_table() || app.busy || app.paused {
            return None;
        }
        let mut r = RECT::default();
        GetWindowRect(app.c(OPTIONS), &mut r);
        Some((
            app.view.limits,
            POINT {
                x: r.right,
                y: r.bottom,
            },
        ))
    }) else {
        return;
    };
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }
    const SHOW: usize = 2000;
    const OFF: usize = 2001;
    const CPU: usize = 2010;
    const RAM: usize = 2020;
    const PROCESSOR: [(Option<u8>, &str); 6] = [
        (None, "&CPU alerts off"),
        (Some(1), "CPU ≥ &1%"),
        (Some(5), "CPU ≥ &5%"),
        (Some(10), "CPU ≥ 1&0%"),
        (Some(25), "CPU ≥ &25%"),
        (Some(50), "CPU ≥ 50%"),
    ];
    const MEMORY: [(Option<u32>, &str); 7] = [
        (None, "&RAM alerts off"),
        (Some(64), "RAM ≥ &64 MiB"),
        (Some(256), "RAM ≥ 256 &MiB"),
        (Some(512), "RAM ≥ 512 Mi&B"),
        (Some(1024), "RAM ≥ 1 &GiB"),
        (Some(2048), "RAM ≥ 2 G&iB"),
        (Some(4096), "RAM ≥ &4 GiB"),
    ];
    let available = if limits.enabled() {
        MF_STRING
    } else {
        MF_GRAYED
    };
    AppendMenuW(menu, available, SHOW, w!("&Show matches\tis:alert"));
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    for (i, (value, label)) in PROCESSOR.iter().enumerate() {
        AppendMenuW(
            menu,
            if *value == limits.cpu {
                MF_CHECKED
            } else {
                MF_STRING
            },
            CPU + i,
            wide(label).as_ptr(),
        );
    }
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    for (i, (value, label)) in MEMORY.iter().enumerate() {
        AppendMenuW(
            menu,
            if *value == limits.memory_mib {
                MF_CHECKED
            } else {
                MF_STRING
            },
            RAM + i,
            wide(label).as_ptr(),
        );
    }
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    AppendMenuW(menu, available, OFF, w!("Turn &off all alerts"));
    let cmd = track(h, menu, anchor, TPM_RIGHTALIGN);
    DestroyMenu(menu);
    if cmd == 0 {
        return;
    }
    APP.with(|slot| {
        let mut state = slot.borrow_mut();
        let Some(app) = state.as_mut() else {
            return;
        };
        if !app.live_table() || app.busy || app.paused {
            return;
        }
        match cmd {
            SHOW => return app.set_search("is:alert"),
            OFF => limits = Default::default(),
            id if (CPU..CPU + PROCESSOR.len()).contains(&id) => limits.cpu = PROCESSOR[id - CPU].0,
            id if (RAM..RAM + MEMORY.len()).contains(&id) => limits.memory_mib = MEMORY[id - RAM].0,
            _ => return,
        }
        if limits == app.view.limits {
            return;
        }
        app.view.limits = limits;
        app.view.update_alerts();
        if !limits.enabled() && app.query() == "is:alert" {
            app.set_search("");
        } else if app
            .query()
            .split_whitespace()
            .any(|token| token == "is:alert")
        {
            app.rebuild(Update::Filter);
        }
        InvalidateRect(app.list, null(), 0);
        app.sync();
    });
}

pub(super) unsafe fn columns_menu(h: HWND, coords: isize) {
    let Some((cols, mut anchor)) = APP.with(|slot| {
        let state = slot.try_borrow().ok()?;
        let app = state.as_ref()?;
        if !app.live_table() {
            return None;
        }
        let mut r = RECT::default();
        GetWindowRect(app.header(), &mut r);
        Some((
            app.live_columns,
            POINT {
                x: r.left + app.px(18),
                y: r.bottom,
            },
        ))
    }) else {
        return;
    };
    if coords != 0 && coords != -1 {
        anchor = POINT {
            x: coords as i16 as i32,
            y: (coords >> 16) as i16 as i32,
        };
    }
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }
    AppendMenuW(
        menu,
        MF_STRING,
        columns::NEWEST,
        wide("&Newest first\tCtrl+Shift+R").as_ptr(),
    );
    AppendMenuW(
        menu,
        MF_STRING,
        columns::MEMORY,
        wide("Compare &memory\tCtrl+Shift+B").as_ptr(),
    );
    if cols.comparing() {
        AppendMenuW(
            menu,
            MF_STRING,
            columns::REBASE,
            wide("Reset memory &baseline").as_ptr(),
        );
    }
    AppendMenuW(menu, MF_STRING, columns::IO, wide("&I/O layout").as_ptr());
    AppendMenuW(
        menu,
        MF_STRING,
        columns::RESET,
        wide("&Default columns").as_ptr(),
    );
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    for (id, name) in columns::CHOICES.iter().enumerate() {
        let mut flags = if cols.contains(id) {
            MF_CHECKED
        } else {
            MF_STRING
        };
        if id == 0 {
            flags |= MF_GRAYED;
        }
        AppendMenuW(menu, flags, columns::FIRST + id, wide(name).as_ptr());
    }
    let cmd = track(h, menu, anchor, TPM_RIGHTBUTTON);
    DestroyMenu(menu);
    if cmd != 0 {
        send(h, WM_COMMAND, cmd, 0);
    }
}

pub(super) unsafe fn navigation(h: HWND) {
    let mut r = RECT::default();
    if GetWindowRect(GetDlgItem(h, NAV as i32), &mut r) == 0 {
        return;
    }
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }
    for (i, (label, _, _)) in navigation::ITEMS.iter().enumerate() {
        if matches!(i, 6 | 10) {
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
        }
        let current = send(GetDlgItem(h, (NAV_FIRST + i) as i32), BM_GETCHECK, 0, 0) != 0;
        AppendMenuW(
            menu,
            if current { MF_CHECKED } else { MF_STRING },
            NAV_FIRST + i,
            wide(label).as_ptr(),
        );
    }
    let id = track(
        h,
        menu,
        POINT {
            x: r.left,
            y: r.bottom,
        },
        TPM_LEFTALIGN,
    );
    DestroyMenu(menu);
    if id != 0 {
        send(h, WM_COMMAND, id, 0);
    }
}
pub(super) unsafe fn options(h: HWND, at: Option<POINT>) {
    let Some((
        anchor,
        theme,
        contrast,
        launch,
        export,
        frozen,
        watch_pins,
        pinned,
        tray_enabled,
        suspended,
        reviewing,
        system,
        panel,
        file,
        network,
        gpu,
        scheduling,
        image,
        threads,
        users,
        windows,
        history,
        catalog,
    )) = APP.with(|slot| {
        let state = slot.try_borrow().ok()?;
        let app = state.as_ref()?;
        let mut anchor = RECT::default();
        GetWindowRect(app.c(OPTIONS), &mut anchor);
        let theme = match app.override_dark {
            None => SYSTEM_THEME,
            Some(false) => LIGHT_THEME,
            Some(true) => DARK_THEME,
        };
        Some((
            anchor,
            theme,
            app.theme.contrast,
            (app.nav_page().is_some() && at.is_none()).then_some(!app.busy && !app.paused),
            app.can_export(),
            (app.watch.is_none() && app.review.is_none() && app.panel.is_none())
                .then_some(app.view.frozen),
            (app.live_table() && app.view.pin_count() > 0)
                .then(|| (app.view.pin_count(), !app.busy && !app.stale())),
            app.is_topmost(),
            app.tray_enabled,
            app.suspensions.len(),
            app.review.is_some(),
            app.system_history().map(|h| {
                (
                    h.processors.is_some(),
                    h.kernel,
                    h.traffic.is_some(),
                    h.memory.is_some(),
                    h.processors.as_ref().map(|g| (g.expanded, g.count() > 0)),
                    h.processors
                        .as_ref()
                        .filter(|g| g.can_group())
                        .map(|g| g.physical()),
                )
            }),
            app.panel.is_some(),
            app.file_lookup().map(|f| f.result.is_some()),
            app.network().map(|n| (n.hold, n.current().is_some())),
            app.gpu().map(|g| (g.hold, g.target.is_some())),
            app.scheduling().is_some(),
            app.image_info().map(|i| {
                (
                    matches!(i.result, Some(Ok(_))),
                    i.tab(),
                    i.digest().is_some(),
                )
            }),
            app.threads().is_some(),
            app.users().is_some() || app.family().is_some(),
            app.windows().map(|v| {
                (
                    window_list::selected(app),
                    v.current()
                        .filter(|e| e.window.target.owner.born != 0)
                        .map(|e| e.window.hung),
                    window_list::closable(app),
                    v.owner.is_some(),
                )
            }),
            app.app_history().is_some(),
            app.catalog().map(|c| {
                (
                    c.services(),
                    c.hold,
                    c.current().is_some(),
                    c.current()
                        .is_some_and(|r| r.pid != 0 || r.source == crate::catalog::Source::Folder),
                )
            }),
        ))
    })
    else {
        return;
    };
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return;
    }
    if let Some(enabled) = launch {
        AppendMenuW(
            menu,
            if enabled { MF_STRING } else { MF_GRAYED },
            RUN_TASK,
            wide(if system.is_some() {
                "Run new task…\tCtrl+R"
            } else {
                "Run new tas&k…\tCtrl+R"
            })
            .as_ptr(),
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
    }
    if frozen.is_some() || reviewing {
        AppendMenuW(menu, MF_STRING, REFRESH_NOW, w!("Refresh n&ow\tF5"));
        AppendMenuW(
            menu,
            if export { MF_STRING } else { MF_GRAYED },
            EXPORT,
            w!("Ex&port table as CSV…\tCtrl+E"),
        );
        if frozen.is_some() {
            let label = if suspended == 0 {
                "Resourc&e alerts…\tCtrl+Shift+A"
            } else {
                "Resource alerts…\tCtrl+Shift+A"
            };
            AppendMenuW(menu, MF_STRING, ALERTS, wide(label).as_ptr());
            AppendMenuW(
                menu,
                MF_STRING,
                leaders::OPEN,
                w!("Top processes\tCtrl+Shift+I"),
            );
            if let Some((count, enabled)) = watch_pins {
                let ok = count <= crate::watch::group::LIMIT;
                let label = if ok {
                    format!("Watch pinned ({count})\tCtrl+Shift+Enter")
                } else {
                    "Watch pinned (up to 8)".into()
                };
                action_item(menu, WATCH_PINS, wide(&label).as_ptr(), ok && enabled);
            }
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
    }
    if let Some((services, hold, has_row, can_show)) = catalog {
        AppendMenuW(
            menu,
            MF_STRING,
            CAT_REFRESH,
            wide("Refresh &now\tF5").as_ptr(),
        );
        if services {
            AppendMenuW(
                menu,
                MF_STRING,
                CAT_HOLD,
                wide(if hold {
                    "&Resume updates"
                } else {
                    "&Pause updates"
                })
                .as_ptr(),
            );
        } else {
            AppendMenuW(
                menu,
                MF_STRING,
                CAT_SETTINGS,
                wide("Startup &settings ↗").as_ptr(),
            );
        }
        AppendMenuW(
            menu,
            if can_show { MF_STRING } else { MF_GRAYED },
            CAT_SHOW,
            wide(if services {
                "Show &process\tEnter"
            } else {
                "Show in &folder\tEnter"
            })
            .as_ptr(),
        );
        AppendMenuW(
            menu,
            if has_row { MF_STRING } else { MF_GRAYED },
            CAT_COPY,
            wide("&Copy entry\tCtrl+Shift+C").as_ptr(),
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
    } else if let Some((hold, has_row)) = network {
        AppendMenuW(
            menu,
            MF_STRING,
            NET_HOLD,
            wide(if hold {
                "&Resume\tSpace"
            } else {
                "&Pause\tSpace"
            })
            .as_ptr(),
        );
        AppendMenuW(
            menu,
            MF_STRING,
            NET_REFRESH,
            wide("Refresh &now\tF5").as_ptr(),
        );
        AppendMenuW(
            menu,
            if has_row { MF_STRING } else { MF_GRAYED },
            NET_COPY,
            wide("&Copy endpoint\tCtrl+C").as_ptr(),
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
    } else if let Some(ready) = file {
        AppendMenuW(
            menu,
            MF_STRING,
            FILE_PICK,
            wide("Choose &another file…\tCtrl+O").as_ptr(),
        );
        AppendMenuW(
            menu,
            if ready { MF_STRING } else { MF_GRAYED },
            FILE_REFRESH,
            wide("&Check again\tF5").as_ptr(),
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
    } else if threads {
        AppendMenuW(
            menu,
            MF_STRING,
            BACK,
            wide("&Back to processes\tEsc").as_ptr(),
        );
        AppendMenuW(
            menu,
            MF_STRING,
            PERF_REFRESH,
            wide("&Refresh threads\tF5").as_ptr(),
        );
    } else if let Some((_, selected, can_close, scoped)) = &windows {
        AppendMenuW(
            menu,
            if *selected == Some(false) {
                MF_STRING
            } else {
                MF_GRAYED
            },
            SWITCH_WINDOW,
            wide("&Switch to window\tEnter").as_ptr(),
        );
        AppendMenuW(
            menu,
            if selected.is_some() {
                MF_STRING
            } else {
                MF_GRAYED
            },
            SHOW_TREE,
            wide("Show in &tree\tCtrl+T").as_ptr(),
        );
        AppendMenuW(
            menu,
            if *can_close { MF_STRING } else { MF_GRAYED },
            CLOSE_WINDOW,
            wide("&Close window…\tCtrl+W").as_ptr(),
        );
        if at.is_some() {
            SetMenuDefaultItem(menu, SWITCH_WINDOW as u32, 0);
        } else {
            if *scoped {
                AppendMenuW(
                    menu,
                    MF_STRING,
                    CLEAR_OWNER,
                    wide("Clear process &filter").as_ptr(),
                );
            }
            AppendMenuW(menu, MF_STRING, PERF_REFRESH, wide("&Refresh\tF5").as_ptr());
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
        }
    } else if history {
        AppendMenuW(menu, MF_STRING, HIST_RESET, wide("&Reset totals").as_ptr());
        AppendMenuW(menu, MF_STRING, HIST_STOP, wide("Stop and &clear").as_ptr());
    } else if users {
        AppendMenuW(menu, MF_STRING, PERF_REFRESH, wide("&Refresh\tF5").as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
    } else if let Some((ready, tab, digest)) = image {
        let command = tab == COMMAND_LINE;
        for (id, label) in [
            (FILE_DETAILS, "F&ile details\tCtrl+1"),
            (FILE_SECURITY, "Sec&urity\tCtrl+2"),
            (COMMAND_LINE, "Co&mmand line\tCtrl+J"),
        ] {
            AppendMenuW(
                menu,
                if id == tab { MF_CHECKED } else { MF_STRING },
                id,
                wide(label).as_ptr(),
            );
        }
        if tab == FILE_SECURITY {
            AppendMenuW(
                menu,
                if digest { MF_STRING } else { MF_GRAYED },
                COPY_HASH,
                wide("Copy &hash\tCtrl+Shift+C").as_ptr(),
            );
        }
        AppendMenuW(
            menu,
            MF_STRING,
            BACK,
            wide("&Back to processes\tEsc").as_ptr(),
        );
        AppendMenuW(menu, MF_STRING, PERF_REFRESH, wide("&Refresh\tF5").as_ptr());
        let flags = if ready { MF_STRING } else { MF_GRAYED };
        if !command {
            AppendMenuW(menu, flags, COPY, wide("Copy &path\tCtrl+C").as_ptr());
        }
        AppendMenuW(menu, flags, LOCATION, wide("&Open folder\tCtrl+L").as_ptr());
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
    } else if gpu.is_some() || scheduling {
        if scheduling || gpu.is_some_and(|(_, process)| process) {
            AppendMenuW(
                menu,
                MF_STRING,
                BACK,
                wide("&Back to processes\tEsc").as_ptr(),
            );
        }
        AppendMenuW(
            menu,
            MF_STRING,
            PERF_REFRESH,
            wide(if scheduling {
                "&Reload settings\tF5"
            } else {
                "Res&can GPUs\tF5"
            })
            .as_ptr(),
        );
        if let Some((hold, _)) = gpu {
            AppendMenuW(
                menu,
                MF_STRING,
                GPU_HOLD,
                wide(if hold {
                    "&Resume\tSpace"
                } else {
                    "&Pause\tSpace"
                })
                .as_ptr(),
            );
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
    } else if panel {
        AppendMenuW(
            menu,
            MF_STRING,
            CLEAR_SPIKES,
            wide("&Clear chart history").as_ptr(),
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
    } else if reviewing {
        AppendMenuW(
            menu,
            MF_STRING,
            CLEAR_EXITS,
            wide("&Clear exit history").as_ptr(),
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
    } else if frozen.is_some() {
        AppendMenuW(
            menu,
            MF_STRING,
            columns::CHOOSE,
            w!("Choose &columns…\tCtrl+Shift+L"),
        );
        AppendMenuW(menu, MF_STRING, FILE_PICK, w!("Find file &users…\tCtrl+O"));
        let pages = submenu(menu, w!("&Go to"));
        for (id, label) in [
            (WINDOWS, w!("&Windows\tCtrl+J")),
            (APP_HISTORY, w!("App &history\tCtrl+Shift+H")),
            (RECENT, w!("Recent e&xits\tCtrl+H")),
            (MONITOR, w!("Perfor&mance\tCtrl+M")),
            (MEMORY_VIEW, w!("Memory &usage\tCtrl+Shift+U")),
            (SPIKES, w!("CPU h&istory\tCtrl+I")),
            (TRAFFIC, w!("Disk and &network\tCtrl+Shift+M")),
            (GPU, w!("&GPU monitor\tCtrl+Shift+G")),
            (STARTUP_APPS, w!("Startup &apps\tCtrl+B")),
            (SERVICES, w!("Ser&vices\tCtrl+S")),
            (USERS, w!("Use&rs\tCtrl+U")),
        ] {
            if matches!(id, MONITOR | STARTUP_APPS) {
                AppendMenuW(pages, MF_SEPARATOR, 0, null());
            }
            AppendMenuW(pages, MF_STRING, id, label);
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
    }
    if let Some((grid, kernel, traffic, memory, detail, grouped)) = system {
        AppendMenuW(
            menu,
            if memory { MF_CHECKED } else { MF_STRING },
            MEMORY_VIEW,
            w!("Memory &usage\tCtrl+Shift+U"),
        );
        AppendMenuW(
            menu,
            if traffic { MF_CHECKED } else { MF_STRING },
            TRAFFIC,
            wide("Disk and &network\tCtrl+Shift+M").as_ptr(),
        );
        AppendMenuW(
            menu,
            if grid { MF_CHECKED } else { MF_STRING },
            PROCESSORS,
            w!("&Processor charts\tCtrl+G"),
        );
        if traffic {
            AppendMenuW(menu, MF_STRING, devices::DISK, w!("Physical disk…\tD"));
            AppendMenuW(menu, MF_STRING, devices::NETWORK, w!("Network adapter…\tA"));
        }
        if grid {
            if let Some((expanded, ready)) = detail {
                AppendMenuW(
                    menu,
                    if ready { MF_STRING } else { MF_GRAYED },
                    EXPAND_CPU,
                    if expanded {
                        w!("Show all &graphs\tEnter")
                    } else {
                        w!("E&xpand chart\tEnter")
                    },
                );
            }
            AppendMenuW(
                menu,
                match grouped {
                    Some(true) => MF_CHECKED,
                    Some(false) => MF_STRING,
                    None => MF_GRAYED,
                },
                GROUP_CORES,
                w!("Group by physical &core\tSpace"),
            );
            AppendMenuW(
                menu,
                if kernel { MF_CHECKED } else { MF_STRING },
                KERNEL,
                wide("Show &kernel times").as_ptr(),
            );
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
    }
    if windows.is_none() || at.is_none() {
        if suspended > 0 {
            AppendMenuW(
                menu,
                MF_STRING,
                RESUME_ALL,
                wide(&format!("R&esume all suspended ({suspended})")).as_ptr(),
            );
            AppendMenuW(menu, MF_SEPARATOR, 0, null());
        }
        let scheme = if contrast { MF_GRAYED } else { MF_STRING };
        for (id, label) in [
            (SYSTEM_THEME, "Use &system theme"),
            (LIGHT_THEME, "&Light theme"),
            (DARK_THEME, "&Dark theme"),
        ] {
            AppendMenuW(menu, scheme, id, wide(label).as_ptr());
        }
        CheckMenuRadioItem(
            menu,
            SYSTEM_THEME as u32,
            DARK_THEME as u32,
            theme as u32,
            MF_BYCOMMAND,
        );
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        for (id, label, checked) in [
            (FREEZE, "&Freeze order", frozen),
            (TOP, "Always on &top", Some(pinned)),
            (MINIMIZE_TRAY, "Minimi&ze to tray", Some(tray_enabled)),
        ] {
            let Some(checked) = checked else { continue };
            AppendMenuW(
                menu,
                if checked { MF_CHECKED } else { MF_STRING },
                id,
                wide(label).as_ptr(),
            );
        }
    }
    let cmd = track(
        h,
        menu,
        at.unwrap_or(POINT {
            x: anchor.right,
            y: anchor.bottom,
        }),
        if at.is_some() {
            TPM_LEFTALIGN
        } else {
            TPM_RIGHTALIGN
        },
    );
    DestroyMenu(menu);
    if matches!(cmd, SWITCH_WINDOW | SHOW_TREE | CLOSE_WINDOW) {
        if let Some((before, ..)) = &windows {
            let unchanged = APP.with(|s| {
                let mut state = s.borrow_mut();
                let Some(app) = state.as_mut() else {
                    return false;
                };
                if before.is_some() && window_list::selected(app) == *before {
                    return true;
                }
                app.note("Window changed. No action taken.");
                InvalidateRect(h, null(), 0);
                false
            });
            if !unchanged {
                return;
            }
        }
    }
    if cmd != 0 {
        send(h, WM_COMMAND, cmd, 0);
    }
}
