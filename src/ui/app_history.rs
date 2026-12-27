use super::*;
use crate::model::apps::Log;

#[derive(Default)]
pub(super) struct History {
    pub saved_search: String,
    query: String,
    pub sort: usize,
    pub order: Vec<usize>,
    pub selected: usize,
    pinned: Option<usize>,
}
impl History {
    fn project(&mut self, log: &Log) {
        let rows = &log.entries;
        self.order.clear();
        self.order
            .extend((0..rows.len()).filter(|&i| rows[i].folded.contains(&self.query)));
        self.order.sort_unstable_by(|&i, &j| {
            let (a, b) = (&rows[i], &rows[j]);
            match self.sort {
                1 => b.change().cmp(&a.change()),
                2 => b.peak.cmp(&a.peak),
                3 => b.instances.cmp(&a.instances),
                _ => b.has_time().cmp(&a.has_time()),
            }
            .then_with(|| a.folded.cmp(&b.folded))
        });
        self.selected = self
            .pinned
            .and_then(|id| self.order.iter().position(|&i| i == id))
            .unwrap_or(0);
        if self.order.is_empty() {
            self.pinned = None;
        }
    }
    fn select(&mut self, pos: usize) {
        self.selected = pos.min(self.order.len().saturating_sub(1));
        self.pinned = self.order.get(self.selected).copied();
    }
    pub fn first(&self, size: usize) -> usize {
        self.selected / size * size
    }
}
#[cfg(test)]
#[test]
fn ranking_follows_selected_executable_across_refreshes() {
    use crate::model::{Details, Row};
    let mut snap = Snapshot {
        at: Instant::now(),
        cpu: None,
        ram: None,
        fallback: false,
        rows: Vec::new(),
    };
    for (i, s) in ["b", "a", "c"].iter().enumerate() {
        snap.rows.push(Row {
            key: Key {
                pid: i as u32 + 10,
                born: 1,
            },
            search: s.to_string(),
            ticks: Some(0),
            memory: Some(i as u64),
            details: Some(Details {
                handles: 0,
                session: 0,
                private_bytes: 50,
            }),
            ..Default::default()
        });
    }
    let mut log = Log::default();
    log.observe(&snap);
    let mut v = History::default();
    v.project(&log);
    assert_eq!(v.order, [1, 0, 2]);
    v.select(2);
    assert_eq!(v.first(2), 2);
    snap.at += Duration::from_secs(1);
    snap.rows[2].ticks = Some(30);
    snap.rows[0].details.as_mut().unwrap().private_bytes = 75;
    log.observe(&snap);
    v.project(&log);
    assert_eq!((v.selected, v.order[v.selected]), (0, 2));
    v.sort = 1;
    v.project(&log);
    assert_eq!(v.order, [0, 1, 2]);
    assert_eq!(v.selected, 2);
    v.query = "absent".into();
    v.project(&log);
    assert!(v.order.is_empty() && v.pinned.is_none());
}

impl App {
    pub(super) fn app_history(&self) -> Option<&History> {
        match &self.panel.as_ref()?.page {
            panel::Page::Apps(v) => Some(v),
            _ => None,
        }
    }
    fn history_mut(&mut self) -> Option<&mut History> {
        match &mut self.panel.as_mut()?.page {
            panel::Page::Apps(v) => Some(v),
            _ => None,
        }
    }
    pub(super) fn project_history(&mut self) {
        if let (Some(panel::Page::Apps(v)), Some(log)) =
            (self.panel.as_mut().map(|p| &mut p.page), &self.app_log)
        {
            v.project(log);
        }
    }
    pub(super) fn history_size(&self) -> usize {
        ((self.height - self.px(257)) / self.px(35)).max(1) as usize
    }
    pub(super) fn history_columns(&self) -> [i32; 5] {
        [500, 378, 258, 145, 43].map(|x| self.page_width() - self.px(x))
    }
    fn restart_history(&mut self) {
        // A cached snapshot could predate Reset by an entire refresh interval.
        self.app_log = Some(Box::<Log>::default());
        if let Some(v) = self.history_mut() {
            v.pinned = None;
        }
        self.project_history();
        let _ = self.workers.control.send(Control::Refresh);
    }
    pub(super) unsafe fn show_app_history(&mut self) {
        if !self.live_table() {
            return;
        }
        let view = History {
            saved_search: text(self.edit),
            ..Default::default()
        };
        if !self.show_panel(panel::Page::Apps(Box::new(view))) {
            return;
        }
        if self.app_log.is_none() {
            self.restart_history();
        }
        self.update_control_style();
        send(
            self.edit,
            EM_SETCUEBANNER,
            1,
            w!("Search app history") as isize,
        );
        SetWindowTextW(self.edit, w!(""));
        ShowWindow(self.edit, SW_SHOWNA);
        self.history_action(SEARCH);
        SetFocus(self.edit);
    }
    pub(super) unsafe fn history_action(&mut self, id: usize) {
        match id {
            HIST_RESET => self.restart_history(),
            HIST_STOP => {
                self.app_log = None;
                self.close_panel();
                return;
            }
            HIST_OPEN => {
                let Some(v) = self.app_history() else { return };
                let Some(row) = v
                    .order
                    .get(v.selected)
                    .and_then(|&i| self.app_log.as_ref()?.entries.get(i))
                else {
                    return;
                };
                if row.live == 0 || self.stale() {
                    return;
                }
                let filter = format!("exe:{}", row.name);
                self.close_panel();
                if self.view.mode != Mode::List {
                    self.rebuild(Update::Mode(Mode::List, None));
                }
                self.set_search(&filter);
                return;
            }
            SEARCH | CLEAR => {
                if id == CLEAR {
                    SetWindowTextW(self.edit, w!(""));
                    SetFocus(self.edit);
                }
                let value = text(self.edit);
                ShowWindow(
                    self.c(CLEAR),
                    if value.is_empty() { SW_HIDE } else { SW_SHOWNA },
                );
                if let Some(v) = self.history_mut() {
                    v.query = value.trim().to_lowercase();
                    v.pinned = None;
                }
                self.project_history();
                InvalidateRect(self.edit, null(), 0);
            }
            _ => return,
        }
        InvalidateRect(self.h, null(), 0);
    }
    pub(super) unsafe fn history_click(&mut self, pt: POINT) {
        let p = |v| self.px(v);
        let (x, y, w, h) = (pt.x, pt.y, self.page_width(), self.height);
        if (p(55)..p(99)).contains(&y) {
            if (w - p(238)..w - p(139)).contains(&x) {
                self.history_action(HIST_RESET);
            } else if (w - p(137)..w - p(18)).contains(&x) {
                self.history_action(HIST_STOP);
            } else if PtInRect(&self.search_box(), pt) != 0 {
                SetFocus(self.edit);
            }
            return;
        }
        if (h - p(102)..h - p(42)).contains(&y) && x > w - p(160) {
            self.history_action(HIST_OPEN);
            return;
        }
        let columns = self.history_columns();
        let size = self.history_size();
        let row = (y - self.px(149)).div_euclid(self.px(35));
        let header = (self.px(107)..self.px(148)).contains(&y);
        let open = x > w - self.px(43);
        let Some(v) = self.history_mut() else { return };
        if header {
            let Some(i) = columns.windows(2).position(|r| (r[0]..r[1]).contains(&x)) else {
                return;
            };
            v.sort = i;
            v.pinned = None;
            self.project_history();
        } else if (0..size as i32).contains(&row) {
            let pos = v.first(size) + row as usize;
            if pos >= v.order.len() {
                return;
            }
            v.select(pos);
            if open {
                self.history_action(HIST_OPEN);
                return;
            }
        } else {
            return;
        }
        SetFocus(self.h);
        InvalidateRect(self.h, null(), 0);
    }
    pub(super) unsafe fn history_key(&mut self, key: u16, ctrl: bool) -> bool {
        let focus = GetFocus();
        let editing = focus == self.edit;
        let size = self.history_size();
        match key {
            VK_ESCAPE if GetWindowTextLengthW(self.edit) > 0 => self.history_action(CLEAR),
            VK_ESCAPE => self.close_panel(),
            VK_F if ctrl => {
                SetFocus(self.edit);
                send(self.edit, EM_SETSEL, 0, -1);
            }
            VK_A if ctrl && editing => {
                send(self.edit, EM_SETSEL, 0, -1);
            }
            VK_RETURN if editing || focus == self.h => self.history_action(HIST_OPEN),
            VK_F5 => {
                let _ = self.workers.control.send(Control::Refresh);
            }
            VK_HOME | VK_END if editing => return false,
            VK_LEFT | VK_RIGHT if !editing && focus == self.h => {
                if let Some(v) = self.history_mut() {
                    v.sort = (v.sort + if key == VK_LEFT { 3 } else { 1 }) % 4;
                    v.pinned = None;
                }
                self.project_history();
            }
            VK_DOWN | VK_UP | VK_NEXT | VK_PRIOR | VK_HOME | VK_END => {
                if let Some(v) = self.history_mut() {
                    v.select(match key {
                        VK_HOME => 0,
                        VK_END => v.order.len(),
                        VK_UP => v.selected.saturating_sub(1),
                        VK_PRIOR => v.selected.saturating_sub(size),
                        VK_NEXT => v.selected + size,
                        _ if editing => v.selected,
                        _ => v.selected + 1,
                    });
                }
                SetFocus(self.h);
            }
            _ => return false,
        }
        InvalidateRect(self.h, null(), 0);
        true
    }
}
