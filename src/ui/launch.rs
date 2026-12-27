use super::*;
use crate::actions::launch::{Launch, Outcome};
use std::{
    cell::Cell,
    sync::mpsc::{self, Receiver, TryRecvError},
};
use windows_sys::Win32::{
    Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE},
    UI::{
        Controls::Dialogs::*,
        Shell::{DefSubclassProc, SetWindowSubclass},
    },
};

const PROGRAM: i32 = 211;
const ARGS: i32 = 212;
const FOLDER: i32 = 213;
const BROWSE: i32 = 214;
const FOLLOW: i32 = 215;
const STATUS_TEXT: i32 = 216;
const HINT: &str = "Use a full .exe path or a Windows tool name like notepad.";

struct Form {
    theme: Palette,
    pending: RefCell<Option<Receiver<Outcome>>>,
    started: Cell<Option<(Key, Instant)>>,
    follow: Cell<bool>,
    error: Cell<bool>,
}

pub(super) unsafe fn show(owner: HWND) {
    let Some(theme) = APP.with(|s| {
        let state = s.try_borrow().ok()?;
        let a = state.as_ref()?;
        (!a.busy && !a.paused && a.nav_page().is_some() && IsWindowEnabled(owner) != 0)
            .then_some(a.theme)
    }) else {
        return;
    };
    let form = Form {
        theme,
        pending: RefCell::new(None),
        started: Cell::new(None),
        follow: Cell::new(true),
        error: Cell::new(false),
    };
    // The dialog owns its message loop. Keep the main window free to apply snapshots.
    let result = DialogBoxParamW(
        GetModuleHandleW(null()),
        121usize as *const u16,
        owner,
        Some(dialog),
        std::ptr::from_ref(&form) as isize,
    );
    if result == -1 {
        MessageBoxW(
            owner,
            w!("Could not open Run new task."),
            w!("Pulse"),
            MB_ICONWARNING,
        );
        return;
    }
    let Some((key, _)) = form.started.get() else {
        return;
    };
    APP.with(|s| {
        let mut state = s.borrow_mut();
        let Some(a) = state.as_mut() else {
            return;
        };
        let selected = result == IDOK as isize
            && form.follow.get()
            && !a.busy
            && !a.paused
            && a.nav_page().is_some()
            && has_process(a, key);
        if selected {
            a.open_destination(NAV_FIRST);
            a.rebuild(Update::Mode(a.view.mode, Some(key)));
            SetFocus(a.list);
        }
        let suffix = if form.follow.get() && !selected {
            " · No matching live instance"
        } else {
            ""
        };
        a.note(&format!("Started PID {}{suffix}", key.pid));
        a.sync();
    });
}

fn has_process(a: &App, key: Key) -> bool {
    !a.error
        && key.born != 0
        && a.view
            .snap
            .as_ref()
            .is_some_and(|s| s.rows.iter().any(|r| r.key == key))
}

unsafe fn browse(h: HWND) {
    let mut buffer = vec![0u16; 32768];
    let mut picker = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: h,
        lpstrTitle: w!("Choose a program"),
        lpstrFilter: w!("Programs (*.exe)\0*.exe\0"),
        lpstrFile: buffer.as_mut_ptr(),
        nMaxFile: buffer.len() as u32,
        Flags: OFN_EXPLORER
            | OFN_NOCHANGEDIR
            | OFN_FILEMUSTEXIST
            | OFN_PATHMUSTEXIST
            | OFN_DONTADDTORECENT
            | OFN_HIDEREADONLY
            | OFN_NOTESTFILECREATE
            | OFN_NODEREFERENCELINKS,
        ..Default::default()
    };
    if GetOpenFileNameW(&mut picker) != 0 {
        SetDlgItemTextW(h, PROGRAM, buffer.as_ptr());
        SetFocus(GetDlgItem(h, ARGS));
    } else if CommDlgExtendedError() != 0 {
        MessageBoxW(
            h,
            w!("Could not open the file picker. Enter the full program path instead."),
            w!("Pulse"),
            MB_ICONWARNING,
        );
    }
}

impl Form {
    unsafe fn status(&self, h: HWND, msg: &str, error: bool) {
        self.error.set(error);
        SetDlgItemTextW(h, STATUS_TEXT, wide(msg).as_ptr());
    }
    unsafe fn enable(&self, h: HWND, enabled: bool) {
        for id in [PROGRAM, ARGS, FOLDER, BROWSE, FOLLOW, IDOK] {
            EnableWindow(GetDlgItem(h, id), enabled as i32);
        }
        SetDlgItemTextW(
            h,
            IDCANCEL,
            if enabled { w!("Cancel") } else { w!("Dismiss") },
        );
        SetFocus(GetDlgItem(h, if enabled { PROGRAM } else { IDCANCEL }));
    }
    unsafe fn submit(&self, h: HWND) {
        if self.pending.borrow().is_some()
            || self.started.get().is_some()
            || IsWindowEnabled(h) == 0
        {
            return;
        }
        let job = Launch {
            program: text(GetDlgItem(h, PROGRAM)),
            args: text(GetDlgItem(h, ARGS)),
            folder: text(GetDlgItem(h, FOLDER)),
        };
        if job.program.trim().is_empty() {
            self.status(h, "Choose a program to run.", true);
            SetFocus(GetDlgItem(h, PROGRAM));
            return;
        }
        if SetTimer(h, 1, 50, None) == 0 {
            self.status(h, "The launcher is unavailable. Try again.", true);
            return;
        }
        self.follow
            .set(IsDlgButtonChecked(h, FOLLOW) == BST_CHECKED);
        let (tx, rx) = mpsc::channel();
        *self.pending.borrow_mut() = Some(rx);
        self.status(h, "Starting the program…", false);
        self.enable(h, false);
        APP.with(|s| {
            if let Some(app) = s.borrow_mut().as_mut() {
                app.workers.request(Request::Launch(job, tx));
            }
        });
    }
    unsafe fn tick(&self, h: HWND) {
        let response = self.pending.borrow().as_ref().map(Receiver::try_recv);
        if let Some(reply) = response {
            let result = match reply {
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => Err("The launcher is unavailable."),
                Ok(outcome) => outcome,
            };
            self.pending.borrow_mut().take();
            match result {
                Err(msg) => {
                    KillTimer(h, 1);
                    self.enable(h, true);
                    self.status(h, msg, true);
                    return;
                }
                Ok(key) => {
                    self.started.set(Some((key, Instant::now())));
                    APP.with(|s| {
                        if let Some(a) = s.borrow().as_ref() {
                            let _ = a.workers.control.send(Control::Refresh);
                        }
                    });
                    self.status(h, "Locating the new process…", false);
                }
            }
        }
        if let Some((key, at)) = self.started.get() {
            if !self.follow.get()
                || key.born == 0
                || at.elapsed() >= Duration::from_secs(2)
                || APP.with(|s| s.borrow().as_ref().is_some_and(|a| has_process(a, key)))
            {
                EndDialog(h, IDOK as isize);
            }
        }
    }

    unsafe fn paint(&self, h: HWND) {
        let mut ps = PAINTSTRUCT::default();
        let dc = BeginPaint(h, &mut ps);
        let t = self.theme;
        let p = |n: i32| (GetDpiForWindow(h) as i32 * n + 48) / 96;
        for id in [PROGRAM, ARGS, FOLDER] {
            let edit = GetDlgItem(h, id);
            let mut r = RECT::default();
            GetWindowRect(edit, &mut r);
            MapWindowPoints(null_mut(), h, (&mut r as *mut RECT).cast(), 2);
            InflateRect(&mut r, p(9), p(7));
            paint::rounded(
                dc,
                r,
                p(12),
                t.panel,
                if GetFocus() == edit { t.teal } else { t.edge },
            );
        }
        EndPaint(h, &ps);
    }

    unsafe fn button(&self, h: HWND, d: &DRAWITEMSTRUCT) {
        let t = self.theme;
        let r = d.rcItem;
        let dc = d.hDC;
        let focused = d.itemState & ODS_FOCUS != 0;
        let off = d.itemState & ODS_DISABLED != 0;
        let primary = d.CtlID as i32 == IDOK && !off;
        let pressed = d.itemState & ODS_SELECTED != 0;
        let bg = if primary {
            if t.contrast {
                t.selected
            } else if pressed {
                t.blue
            } else {
                t.accent
            }
        } else if pressed {
            t.edge
        } else {
            t.panel
        };
        let fg = if off {
            t.muted
        } else if primary {
            t.on_accent
        } else {
            t.text
        };
        let saved = SaveDC(dc);
        SetDCBrushColor(dc, t.bg);
        FillRect(dc, &r, GetStockObject(DC_BRUSH));
        paint::rounded(
            dc,
            r,
            (GetDpiForWindow(h) / 8) as i32,
            bg,
            if focused {
                t.teal
            } else if primary {
                bg
            } else {
                t.edge
            },
        );
        SetBkMode(dc, TRANSPARENT as i32);
        let label = text(d.hwndItem).replace('&', "").replace("...", "…");
        paint::draw(
            dc,
            &label,
            r,
            send(h, WM_GETFONT, 0, 0) as HFONT,
            fg,
            DT_CENTER,
        );
        if focused {
            let mut focus = r;
            InflateRect(&mut focus, -4, -4);
            DrawFocusRect(dc, &focus);
        }
        RestoreDC(dc, saved);
    }
}

// Preserve native editing, keyboard navigation and checkbox accessibility.
// Windows' default empty-edit cue is hard to distinguish on a dark background.
unsafe extern "system" fn field(
    h: HWND,
    msg: u32,
    w: usize,
    l: isize,
    id: usize,
    data: usize,
) -> isize {
    let id = id as i32;
    if msg == WM_CHAR && w == 1 && id != FOLLOW {
        send(h, EM_SETSEL, 0, -1);
        return 0;
    }
    if data != 2
        && matches!(msg, WM_PAINT | WM_PRINTCLIENT)
        && (id == FOLLOW || GetWindowTextLengthW(h) == 0)
    {
        let t = Palette::new(data == 1, false);
        let mut ps = PAINTSTRUCT::default();
        let dc = if msg == WM_PAINT {
            BeginPaint(h, &mut ps)
        } else {
            w as HDC
        };
        let saved = SaveDC(dc);
        let mut r = RECT::default();
        GetClientRect(h, &mut r);
        SetBkMode(dc, TRANSPARENT as i32);
        SetDCBrushColor(dc, if id == FOLLOW { t.bg } else { t.panel });
        FillRect(dc, &r, GetStockObject(DC_BRUSH));
        let font = send(h, WM_GETFONT, 0, 0) as HFONT;
        if id == FOLLOW {
            let checked = send(h, BM_GETCHECK, 0, 0) != 0;
            let enabled = IsWindowEnabled(h) != 0;
            let side = (GetDpiForWindow(h) as i32 * 16 + 48) / 96;
            let y = (r.bottom - side) / 2;
            let mark = RECT {
                left: 1,
                top: y,
                right: 1 + side,
                bottom: y + side,
            };
            let bg = if !enabled {
                t.edge
            } else if checked {
                t.accent
            } else {
                t.panel
            };
            paint::rounded(dc, mark, side / 3, bg, if checked { bg } else { t.muted });
            if checked {
                paint::draw(dc, "✓", mark, font, t.on_accent, DT_CENTER);
            }
            r.left = side + side / 2;
            paint::draw(
                dc,
                &text(h).replace('&', ""),
                r,
                font,
                if enabled { t.text } else { t.muted },
                DT_LEFT,
            );
            if GetFocus() == h {
                DrawFocusRect(dc, &r);
            }
        } else {
            let hint = match id {
                PROGRAM => "Program name or full path",
                ARGS => "Options or files to open",
                _ => "Program folder",
            };
            r.left += 3;
            paint::draw(dc, hint, r, font, t.muted, DT_LEFT);
        }
        RestoreDC(dc, saved);
        if msg == WM_PAINT {
            EndPaint(h, &ps);
        }
        return 0;
    }
    let result = DefSubclassProc(h, msg, w, l);
    if matches!(
        msg,
        WM_SETFOCUS | WM_KILLFOCUS | WM_ENABLE | BM_SETCHECK | BM_SETSTATE | WM_SETTEXT
    ) {
        InvalidateRect(h, null(), 0);
    }
    result
}

unsafe extern "system" fn dialog(h: HWND, m: u32, w: usize, l: isize) -> isize {
    if m == WM_INITDIALOG {
        SetWindowLongPtrW(h, GWLP_USERDATA, l);
    }
    let Some(form) = (GetWindowLongPtrW(h, GWLP_USERDATA) as *const Form).as_ref() else {
        return 0;
    };
    let t = form.theme;
    match m {
        WM_INITDIALOG => {
            let dark = t.dark as i32;
            DwmSetWindowAttribute(
                h,
                DWMWA_USE_IMMERSIVE_DARK_MODE as u32,
                (&dark as *const i32).cast(),
                4,
            );
            for (id, hint) in [
                (PROGRAM, w!("Program name or full path")),
                (ARGS, w!("Options or files to open")),
                (FOLDER, w!("Program folder")),
            ] {
                send(GetDlgItem(h, id), EM_SETLIMITTEXT, 32767, 0);
                send(GetDlgItem(h, id), EM_SETCUEBANNER, 1, hint as isize);
            }
            for id in [PROGRAM, ARGS, FOLDER, FOLLOW] {
                SetWindowSubclass(
                    GetDlgItem(h, id),
                    Some(field),
                    id as usize,
                    if t.contrast { 2 } else { usize::from(t.dark) },
                );
            }
            CheckDlgButton(h, FOLLOW, BST_CHECKED);
            send(h, DM_SETDEFID, IDOK as usize, 0);
            form.status(h, HINT, false);
            SetFocus(GetDlgItem(h, PROGRAM));
            return 0;
        }
        WM_PAINT => form.paint(h),
        WM_DRAWITEM if l != 0 => form.button(h, &*(l as *const DRAWITEMSTRUCT)),
        WM_CTLCOLORDLG | WM_CTLCOLORSTATIC | WM_CTLCOLORBTN | WM_CTLCOLOREDIT => {
            let dc = w as HDC;
            let id = GetDlgCtrlID(l as HWND);
            let edit = matches!(id, PROGRAM | ARGS | FOLDER);
            let bg = if edit { t.panel } else { t.bg };
            let fg = if id == STATUS_TEXT {
                if form.error.get() {
                    t.danger
                } else {
                    t.muted
                }
            } else {
                t.text
            };
            SetTextColor(dc, fg);
            SetBkColor(dc, bg);
            SetDCBrushColor(dc, bg);
            return GetStockObject(DC_BRUSH) as isize;
        }
        WM_COMMAND => {
            let id = (w & 0xffff) as i32;
            match (id, (w >> 16) as u32) {
                (IDOK, 0) => form.submit(h),
                (IDCANCEL, 0) => {
                    EndDialog(h, IDCANCEL as isize);
                }
                (BROWSE, 0) => browse(h),
                (PROGRAM | ARGS | FOLDER, EN_CHANGE) => {
                    if form.error.get() {
                        form.status(h, HINT, false);
                    }
                    if GetWindowTextLengthW(l as HWND) == 0 {
                        InvalidateRect(l as HWND, null(), 0);
                    }
                }
                (PROGRAM | ARGS | FOLDER, EN_SETFOCUS | EN_KILLFOCUS) => {
                    InvalidateRect(h, null(), 0);
                }
                _ => return 0,
            }
        }
        WM_TIMER if w == 1 => form.tick(h),
        WM_CLOSE => {
            EndDialog(h, IDCANCEL as isize);
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(h, GWLP_USERDATA, 0);
            return 0;
        }
        _ => return 0,
    }
    1
}
