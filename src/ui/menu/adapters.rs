//! Network scope and units on the throughput page.
use super::*;
pub(in crate::ui) const OPEN: usize = 2120;
pub(in crate::ui) const ALL: usize = 2121;
const BYTES: usize = 2122;
const BITS: usize = 2123;
const FIRST: usize = 2130;

fn label(name: &str) -> String {
    let mut chars = name.chars();
    let mut text: String = chars
        .by_ref()
        .take(32)
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect();
    if chars.next().is_some() {
        text.push('…');
    }
    text.replace('&', "&&")
}

pub(in crate::ui) unsafe fn show(h: HWND, point: Option<POINT>) {
    let Some((menu, anchor, keys, token)) = APP.with(|slot| {
        let state = slot.try_borrow().ok()?;
        let a = state.as_ref()?;
        if a.paused || a.active_menu.is_some() {
            return None;
        }
        let history = a.system_history()?.traffic.as_ref()?;
        let anchor = if let Some(pt) = point {
            pt
        } else {
            let mut pt = a.adapter_anchor();
            if ClientToScreen(h, &mut pt) == 0 {
                return None;
            }
            pt
        };
        let menu = CreatePopupMenu();
        if menu.is_null() {
            return None;
        }
        let item = |id, text: &str, checked| {
            AppendMenuW(
                menu,
                if checked { MF_CHECKED } else { MF_STRING },
                id,
                wide(text).as_ptr(),
            );
        };
        let chosen = history.adapter().map(|a| a.id);
        item(ALL, "&All hardware adapters", chosen.is_none());
        let mut keys = Vec::new();
        for adapter in &history.adapters {
            let n = keys.len() + 1;
            let prefix = if n <= 9 {
                format!("&{n}   ")
            } else {
                String::new()
            };
            let status = if adapter.active { "" } else { "  (offline)" };
            item(
                FIRST + keys.len(),
                &format!("{prefix}{}{status}", label(&adapter.name)),
                Some(adapter.id) == chosen,
            );
            keys.push(adapter.id);
        }
        if keys.is_empty() {
            action_item(menu, 0, w!("No active hardware adapter"), false);
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        item(BYTES, "&Bytes per second\tKiB/s", !history.bits);
        item(BITS, "B&its per second\tMbps", history.bits);
        Some((menu, anchor, keys, a.watch_token))
    }) else {
        return;
    };
    // The modal menu may span several samples. Apply by interface identity,
    // never by the live index, and reject commands from a previous view.
    let cmd = track(h, menu, anchor, TPM_RIGHTBUTTON);
    DestroyMenu(menu);
    APP.with(|slot| {
        let mut state = slot.borrow_mut();
        let a = state.as_mut()?;
        if token != a.watch_token {
            return None;
        }
        let history = a.traffic_mut()?;
        match cmd {
            ALL => history.choose(None),
            BYTES => history.bits = false,
            BITS => history.bits = true,
            id => history.choose(Some(*keys.get(id.checked_sub(FIRST)?)?)),
        }
        InvalidateRect(h, null(), 0);
        Some(())
    });
}

#[test]
fn adapter_names_cannot_create_menu_commands_or_columns() {
    assert_eq!(label("Wi&Fi\t2\n"), "Wi&&Fi 2 ");
    assert!(label(&"a".repeat(40)).ends_with('…'));
}
