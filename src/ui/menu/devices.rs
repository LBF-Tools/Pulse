//! Disk and network scope and units on the throughput page.
use super::*;
use crate::watch::traffic::DiskMetric;
pub(in crate::ui) const DISK: usize = 2124;
pub(in crate::ui) const NETWORK: usize = 2120;
pub(in crate::ui) fn command(group: usize) -> usize {
    if group == 0 {
        DISK
    } else {
        NETWORK
    }
}
pub(in crate::ui) const ALL: usize = 2121;
const BYTES: usize = 2122;
const BITS: usize = 2123;
const FIRST: usize = 2130;
const IOPS: usize = 2125;
const RESPONSE: usize = 2126;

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

pub(in crate::ui) unsafe fn show(h: HWND, point: Option<POINT>, group: usize) {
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
            let mut pt = a.device_anchor(group);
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
        let chosen = history.device(group).map(|a| &a.id);
        item(
            ALL,
            if group == 0 {
                "&All physical disks"
            } else {
                "&All hardware adapters"
            },
            chosen.is_none(),
        );
        let mut keys = Vec::new();
        for device in history.devices(group) {
            let n = keys.len() + 1;
            let prefix = if n <= 9 {
                format!("&{n}   ")
            } else {
                String::new()
            };
            let status = if device.active { "" } else { "  (offline)" };
            item(
                FIRST + keys.len(),
                &format!("{prefix}{}{status}", label(&device.name)),
                Some(&device.id) == chosen,
            );
            keys.push(device.id.clone());
        }
        if keys.is_empty() {
            action_item(
                menu,
                0,
                if group == 0 {
                    w!("No individual disk counters")
                } else {
                    w!("No active hardware adapter")
                },
                false,
            );
        }
        AppendMenuW(menu, MF_SEPARATOR, 0, null());
        if group == 0 {
            item(
                BYTES,
                "&Bytes per second\tMiB/s",
                history.metric == DiskMetric::Bytes,
            );
            if history.metric == DiskMetric::Operations
                || history.has_metric(DiskMetric::Operations)
            {
                item(
                    IOPS,
                    "&Operations per second\tIOPS",
                    history.metric == DiskMetric::Operations,
                );
            } else {
                action_item(menu, IOPS, w!("Operations unavailable"), false);
            }
            if history.metric == DiskMetric::Response || history.has_metric(DiskMetric::Response) {
                item(
                    RESPONSE,
                    "&Response time\tms",
                    history.metric == DiskMetric::Response,
                );
            } else {
                action_item(menu, RESPONSE, w!("Response time unavailable"), false);
            }
        } else {
            item(BYTES, "&Bytes per second\tKiB/s", !history.bits);
            item(BITS, "B&its per second\tMbps", history.bits);
        }
        Some((menu, anchor, keys, a.watch_token))
    }) else {
        return;
    };
    // The modal menu may span several samples. Apply by device identity,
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
            ALL => history.choose(group, None),
            BYTES if group == 0 => history.set_metric(DiskMetric::Bytes),
            IOPS => history.set_metric(DiskMetric::Operations),
            RESPONSE => history.set_metric(DiskMetric::Response),
            BYTES => history.bits = false,
            BITS => history.bits = true,
            id => history.choose(group, Some(keys.get(id.checked_sub(FIRST)?)?.clone())),
        }
        InvalidateRect(h, null(), 0);
        Some(())
    });
}

#[test]
fn device_names_cannot_create_menu_commands_or_columns() {
    assert_eq!(label("Wi&Fi\t2\n"), "Wi&&Fi 2 ");
    assert!(label(&"a".repeat(40)).ends_with('…'));
}
