//! An on-demand projection of the latest process snapshot, independent of
//! search, pins and grouping. Never attach identities to a newer graph probe.
use super::*;
use crate::model::{spikes::LIMIT, Row};

pub(in crate::ui) const OPEN: usize = 2100;
pub(in crate::ui) const HEADER: usize = OPEN + 1;
const SWITCH: usize = OPEN + 2;
const FIRST: usize = OPEN + 3;

pub(in crate::ui) fn is_row(id: usize) -> bool {
    (FIRST..FIRST + LIMIT).contains(&id)
}

#[derive(Clone, Copy)]
enum Metric {
    Cpu,
    Memory,
}

impl Metric {
    fn other(self) -> Self {
        match self {
            Self::Cpu => Self::Memory,
            Self::Memory => Self::Cpu,
        }
    }
    fn score(self, row: &Row) -> Option<f64> {
        if row.key.born == 0 {
            return None;
        }
        match self {
            Self::Cpu => row.cpu.filter(|&v| v > 0. && v <= 100.),
            Self::Memory => row.memory.filter(|&v| v > 0).map(|v| v as f64),
        }
    }

    fn winners(self, rows: &[Row]) -> Vec<&Row> {
        let mut best: Vec<&Row> = Vec::with_capacity(LIMIT);
        for row in rows {
            let Some(score) = self.score(row) else {
                continue;
            };
            let pos = best.partition_point(|prev| {
                let higher = self.score(prev).unwrap();
                higher > score || (higher == score && prev.key < row.key)
            });
            if pos == LIMIT {
                continue;
            }
            if best.len() == LIMIT {
                best.pop();
            }
            best.insert(pos, row);
        }
        best
    }

    fn caption(self, rank: usize, row: &Row) -> String {
        let mut chars = row.name.chars();
        let mut name: String = chars
            .by_ref()
            .take(24)
            .map(|c| if c.is_control() { ' ' } else { c })
            .collect();
        if chars.next().is_some() {
            name.push('…');
        }
        let value = match self {
            Self::Cpu if row.display_value(2) == Some(0) => "<0.1%".into(),
            Self::Cpu => row.label(2),
            Self::Memory => row.label(3),
        };
        format!(
            "&{rank}    {}\tPID {}\t{value}",
            name.replace('&', "&&"),
            row.key.pid
        )
    }
}

unsafe fn build(a: &App, metric: Metric) -> Option<(HMENU, Vec<Key>)> {
    if !a.live_table() || a.busy || a.paused || a.active_menu.is_some() {
        return None;
    }
    let menu = CreatePopupMenu();
    if menu.is_null() {
        return None;
    }
    let (heading, switch) = match metric {
        Metric::Cpu => ("Top CPU", "Show top &memory usage"),
        Metric::Memory => ("Largest working sets", "Show top &CPU usage"),
    };
    let stale = a.stale();
    let snap = a.view.snap.as_ref();
    let time = snap
        .map(|s| crate::timing::sample_time(s.at))
        .unwrap_or_default();
    let hint = if stale { "Snapshot" } else { "Show in Tree" };
    action_item(
        menu,
        HEADER,
        wide(&format!("{heading}    ·    {time}\t{hint}")).as_ptr(),
        false,
    );
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    let mut keys = Vec::with_capacity(LIMIT);
    if let Some(s) = snap {
        for (i, row) in metric.winners(&s.rows).into_iter().enumerate() {
            let text = wide(&metric.caption(i + 1, row));
            action_item(menu, FIRST + i, text.as_ptr(), !stale);
            keys.push(row.key);
        }
    }
    if keys.is_empty() {
        let empty = match metric {
            Metric::Cpu if snap.is_some_and(|s| s.rows.iter().any(|r| r.cpu.is_some())) => {
                "No active CPU users in this sample"
            }
            Metric::Cpu => "CPU needs two recent readings",
            Metric::Memory => "No working set readings available",
        };
        action_item(menu, 0, wide(empty).as_ptr(), false);
    }
    AppendMenuW(menu, MF_SEPARATOR, 0, null());
    action_item(menu, SWITCH, wide(switch).as_ptr(), true);
    if stale || keys.is_empty() {
        action_item(menu, REFRESH_NOW, w!("&Refresh now"), true);
    }
    Some((menu, keys))
}

// Never hold the window state during the modal menu loop. Its rows keep
// their PID and creation time even when another process takes first place.
pub(in crate::ui) unsafe fn show(h: HWND, coords: Option<isize>) -> bool {
    let Some((mut metric, anchor)) = APP.with(|slot| {
        let state = slot.try_borrow().ok()?;
        let a = state.as_ref()?;
        if !a.live_table() || a.paused || a.busy {
            return None;
        }
        let memory_left = a.width - a.px(18) - a.card_width();
        let metric = if let Some(l) = coords {
            let mut pt = POINT {
                x: l as i16 as i32,
                y: (l >> 16) as i16 as i32,
            };
            if ScreenToClient(h, &mut pt) == 0 || !a.over_metrics(pt) {
                return None;
            }
            if pt.x >= memory_left {
                Metric::Memory
            } else if pt.x < a.metric_left() + a.card_width() + a.px(4) {
                Metric::Cpu
            } else {
                return None;
            }
        } else {
            Metric::Cpu
        };
        let mut anchor = POINT {
            x: a.width - a.px(14),
            y: a.px(60),
        };
        (ClientToScreen(h, &mut anchor) != 0).then_some((metric, anchor))
    }) else {
        return false;
    };
    while let Some((menu, keys)) = APP.with(|slot| build(slot.try_borrow().ok()?.as_ref()?, metric))
    {
        let cmd = track(h, menu, anchor, TPM_RIGHTALIGN | TPM_RIGHTBUTTON);
        DestroyMenu(menu);
        if cmd == SWITCH {
            metric = metric.other();
            continue;
        }
        if cmd == REFRESH_NOW {
            PostMessageW(h, WM_COMMAND, REFRESH_NOW, 0);
        } else if let Some(key) = cmd.checked_sub(FIRST).and_then(|i| keys.get(i)) {
            APP.with(|slot| {
                let mut state = slot.borrow_mut();
                let Some(a) = state.as_mut() else { return };
                if !a.live_table() || a.busy || a.paused {
                    return;
                }
                if a.is_live_key(*key) {
                    a.show_live_key(*key);
                } else {
                    a.note(if a.stale() {
                        "Press F5 to refresh the snapshot."
                    } else {
                        "That process has exited."
                    });
                    a.invalidate_status();
                }
            });
        }
        break;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(pid: u32) -> Row {
        Row {
            key: Key { pid, born: 1 },
            name: "test.exe".into(),
            cpu: Some((pid % 3) as f64),
            memory: Some(u64::from(pid) * 1024),
            ..Default::default()
        }
    }
    #[test]
    fn bounded_lists_use_snapshot_values_and_stable_identity_ties() {
        let mut rows: Vec<_> = (1..=12).rev().map(row).collect();
        rows[0].key.born = 0;
        rows[1].cpu = None;
        rows[2].memory = None;
        let ids = |metric: Metric| {
            metric
                .winners(&rows)
                .into_iter()
                .map(|r| r.key.pid)
                .collect::<Vec<_>>()
        };
        assert_eq!(ids(Metric::Cpu), [2, 5, 8, 1, 4]);
        assert_eq!(ids(Metric::Memory), [11, 9, 8, 7, 6]);
        assert!(Metric::Cpu.winners(&[row(3), Row::default()]).is_empty());
    }
    #[test]
    fn safe_captions_keep_one_shortcut_and_separate_pid_and_value() {
        let mut small = row(8);
        small.cpu = Some(0.01);
        small.name = "A&B\tapp.exe".into();
        assert_eq!(
            Metric::Cpu.caption(1, &small),
            "&1    A&&B app.exe\tPID 8\t<0.1%"
        );
        small.name = "🦀".repeat(90);
        assert!(Metric::Memory.caption(5, &small).encode_utf16().count() < 96);
    }
}
