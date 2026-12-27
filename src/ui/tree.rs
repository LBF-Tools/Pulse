use super::*;
use crate::actions::tree::Plan;
use std::fmt::Write;
use windows_sys::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};

const MEMBERS: i32 = 223;
const CONFIRM: i32 = 225;

struct Review {
    title: String,
    list: String,
    theme: Palette,
}

fn name(s: &str) -> String {
    // A filename cannot insert extra rows or reorder the displayed PID.
    s.chars()
        .map(|ch| {
            let bidi = matches!(
                ch,
                '\u{061c}' | '\u{200e}' | '\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2066}'..='\u{2069}'
            );
            if ch.is_control() || bidi { '�' } else { ch }
        })
        .collect()
}

fn lines(plan: &Plan) -> String {
    let mut list = String::new();
    for m in plan.members() {
        if m.depth > 0 {
            list.push_str("\r\n");
            for _ in 0..m.depth.min(6) {
                list.push_str("    ");
            }
            list.push_str("↳  ");
        }
        let _ = write!(list, "PID {}    {}", m.key.pid, name(&m.name));
        if m.depth == 0 {
            let _ = write!(list, "    ·    Started {}", actions::started(m.key.born));
        } else {
            let _ = write!(list, "    ·    Parent {}", m.parent);
        }
    }
    list
}

pub(super) unsafe fn review(owner: HWND) {
    if IsWindowEnabled(owner) == 0 {
        return;
    }
    let Some((plan, theme)) = APP.with(|slot| {
        let mut state = slot.try_borrow_mut().ok()?;
        let a = state.as_mut()?;
        if !a.live_table() || a.busy || a.stale() {
            return None;
        }
        let key = a.active()?;
        let snap = a.view.snap.as_ref().filter(|s| !s.fallback)?;
        match Plan::build(&snap.rows, key) {
            Ok(plan) => Some((plan, a.theme)),
            Err(msg) => {
                a.note(msg);
                a.sync();
                None
            }
        }
    }) else {
        return;
    };
    let form = Review {
        title: format!("End all {} processes in this tree?", plan.members().len()),
        list: lines(&plan),
        theme,
    };
    // Never hold the window state borrow across the modal message loop.
    let answer = DialogBoxParamW(
        GetModuleHandleW(null()),
        122usize as *const u16,
        owner,
        Some(dialog),
        std::ptr::from_ref(&form) as isize,
    );
    if answer == IDCANCEL as isize {
        return;
    }
    APP.with(|slot| {
        let mut state = slot.borrow_mut();
        let Some(a) = state.as_mut() else {
            return;
        };
        if answer != CONFIRM as isize {
            a.note("Could not display the complete process tree.");
        } else if a.busy || !a.live_table() || a.stale() || a.active() != Some(plan.root()) {
            a.note("Canceled  ·  Refresh and check the selection.");
        } else if !a
            .view
            .snap
            .as_ref()
            .is_some_and(|s| !s.fallback && plan.matches(&s.rows))
        {
            a.note("Canceled  ·  Process tree changed.");
        } else {
            a.busy = true;
            a.note("Verifying process tree…");
            a.workers.request(Request::EndTree(plan));
        }
        a.sync();
    });
}

unsafe extern "system" fn dialog(h: HWND, m: u32, w: usize, l: isize) -> isize {
    if m == WM_INITDIALOG {
        SetWindowLongPtrW(h, GWLP_USERDATA, l);
    }
    let Some(form) = (GetWindowLongPtrW(h, GWLP_USERDATA) as *const Review).as_ref() else {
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
            let edit = GetDlgItem(h, MEMBERS);
            if t.dark {
                SetWindowTheme(edit, w!("DarkMode_Explorer"), null());
            }
            send(edit, EM_SETLIMITTEXT, 0, 0);
            if SetDlgItemTextW(h, 221, wide(&form.title).as_ptr()) == 0
                || SetWindowTextW(edit, wide(&form.list).as_ptr()) == 0
                || text(edit) != form.list
            {
                EndDialog(h, -1);
                return 1;
            }
            App::edit_scrollbar(edit);
            send(edit, EM_SETSEL, 0, 0);
            send(edit, EM_SCROLLCARET, 0, 0);
            send(h, DM_SETDEFID, IDCANCEL as usize, 0);
            SetFocus(GetDlgItem(h, IDCANCEL));
            return 0;
        }
        WM_COMMAND if w == CONFIRM as usize && l as HWND == GetDlgItem(h, CONFIRM) => {
            EndDialog(h, CONFIRM as isize);
        }
        WM_COMMAND if w == IDCANCEL as usize || w == IDOK as usize => {
            EndDialog(h, IDCANCEL as isize);
        }
        WM_CLOSE => {
            EndDialog(h, IDCANCEL as isize);
        }
        WM_DRAWITEM if l != 0 => {
            let d = &*(l as *const DRAWITEMSTRUCT);
            launch::dialog_button(h, d, t, d.CtlID as i32 == CONFIRM);
        }
        WM_CTLCOLORDLG | WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT | WM_CTLCOLORBTN => {
            let dc = w as HDC;
            let id = GetDlgCtrlID(l as HWND);
            let bg = if id == MEMBERS { t.panel } else { t.bg };
            SetTextColor(
                dc,
                match id {
                    221 => t.danger,
                    224 => t.muted,
                    _ => t.text,
                },
            );
            SetBkColor(dc, bg);
            SetDCBrushColor(dc, bg);
            return GetStockObject(DC_BRUSH) as isize;
        }
        WM_NCDESTROY => {
            SetWindowLongPtrW(h, GWLP_USERDATA, 0);
            return 0;
        }
        _ => return 0,
    }
    1
}

#[cfg(test)]
mod tests {
    #[test]
    fn preview_names_cannot_insert_lines_or_reverse_text() {
        assert_eq!(super::name("a\r\nb\t\u{202e}c.exe"), "a��b��c.exe");
        assert_eq!(super::name("作業 & tools.exe"), "作業 & tools.exe");
    }
}
