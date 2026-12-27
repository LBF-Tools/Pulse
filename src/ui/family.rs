//! An on-demand view of one live process and its verified descendants.
//! Indices refer only to the current snapshot and are rebuilt before it is installed.
use super::*;
#[cfg(test)]
mod tests;
use crate::model::{is_parent, Row};
use std::collections::{HashMap, VecDeque};

pub(super) const ROW_TOP: i32 = 248;
pub(super) const ROW_HEIGHT: i32 = 36;
pub(super) const METRICS: [usize; 4] = [2, 3, 6, 7];

#[derive(Default, Debug, Copy, Clone)]
pub(super) struct Reading {
    pub value: Option<f64>,
    pub partial: bool,
}
impl Reading {
    fn add(&mut self, n: Option<f64>) {
        match n {
            Some(n) => *self.value.get_or_insert(0.) += n,
            None => self.partial = true,
        }
    }
    pub fn label(self, metric: usize) -> String {
        let Some(n) = self.value else {
            return "—".into();
        };
        let mut s = match metric {
            0 => format!("{n:.1}%"),
            1 if n >= 1073741824. => format!("{:.2} GiB", n / 1073741824.),
            1 => format!("{:.1} MiB", n / 1048576.),
            _ => crate::model::rate_label(Some(n as u64)),
        };
        if self.partial {
            s.insert(0, '≥');
        }
        s
    }
}

pub(super) struct Family {
    pub root: Key,
    pub name: String,
    pub members: Vec<usize>,
    pub sort: usize,
    pub selected: Option<usize>,
    pub totals: [Reading; 4],
    pub history: VecDeque<(Instant, [Option<f64>; 4])>,
    pub uncertain: bool,
    // A linked list of children per parent avoids allocating a Vec per PID per scan.
    heads: HashMap<u32, usize>,
    next: Vec<Option<usize>>,
    selection: Option<Key>,
}

impl Family {
    fn new(row: &Row, snap: &Snapshot) -> Self {
        let mut view = Self {
            root: row.key,
            name: row.name.clone(),
            members: Vec::new(),
            sort: 1,
            selected: None,
            selection: None,
            totals: Default::default(),
            history: VecDeque::new(),
            uncertain: false,
            heads: HashMap::new(),
            next: Vec::new(),
        };
        view.update(snap);
        view.select(0, &snap.rows);
        view
    }

    pub fn first(&self, size: usize) -> usize {
        self.selected.unwrap_or(0) / size * size
    }

    fn select(&mut self, pos: usize, rows: &[Row]) {
        self.selected = self.members.get(pos).map(|_| pos);
        self.selection = self.members.get(pos).map(|&i| rows[i].key);
    }

    fn rank(&mut self, rows: &[Row]) {
        let col = METRICS[self.sort];
        self.members.sort_unstable_by_key(|&i| {
            let r = &rows[i];
            (
                std::cmp::Reverse(if col == 3 {
                    r.memory
                } else {
                    r.display_value(col)
                }),
                r.key.pid,
            )
        });
        self.selected = self
            .selection
            .and_then(|key| self.members.iter().position(|&i| rows[i].key == key));
        if self.selected.is_none() {
            self.selection = None;
        }
    }

    fn update(&mut self, s: &Snapshot) {
        let rows = &s.rows;
        self.members.clear();
        self.totals = Default::default();
        self.uncertain = false;
        self.heads.clear();
        self.next.clear();
        for (i, r) in rows.iter().enumerate() {
            if r.key == self.root && r.key.born != 0 {
                self.members.push(i);
            }
            self.next.push(self.heads.insert(r.parent, i));
        }
        let mut pos = 0;
        while pos < self.members.len() {
            let row = &rows[self.members[pos]];
            self.totals[0].add(row.cpu);
            self.totals[1].add(row.memory.map(|n| n as f64));
            for i in 0..2 {
                self.totals[2 + i].add(row.io.map(|io| io[i] as f64));
            }
            // Remove each chain once. Strict birth order rejects stale links and cycles.
            let mut child = self.heads.remove(&row.key.pid);
            while let Some(i) = child {
                let r = &rows[i];
                if is_parent(row.key, r) {
                    self.members.push(i);
                } else if r.key.born == 0 || r.key.born == row.key.born {
                    self.uncertain = true;
                }
                child = self.next[i];
            }
            pos += 1;
        }
        self.rank(rows);
        if self.uncertain {
            for total in &mut self.totals {
                total.partial = true;
            }
        }
        let at = s.at;
        if self
            .history
            .back()
            .is_some_and(|(t, _)| at.saturating_duration_since(*t) > Duration::from_secs(8))
        {
            self.history.clear();
        }
        while self.history.len() >= 128
            || self
                .history
                .front()
                .is_some_and(|(t, _)| at.saturating_duration_since(*t) > Duration::from_secs(60))
        {
            self.history.pop_front();
        }
        self.history.push_back((
            at,
            self.totals.map(|r| if r.partial { None } else { r.value }),
        ));
    }
}

impl App {
    pub(super) fn family(&self) -> Option<&Family> {
        match &self.panel.as_ref()?.page {
            panel::Page::Family(v) => Some(v),
            _ => None,
        }
    }
    unsafe fn family_caption(&self) {
        let Some(v) = self.family() else {
            return;
        };
        let count = v.members.len();
        let state = match count {
            0 => "Unavailable".into(),
            1 => "1 process".into(),
            _ => format!("{count} processes"),
        };
        SetWindowTextW(
            self.h,
            wide(&format!(
                "Pulse — Family usage  ·  PID {}  ·  {state}",
                v.root.pid
            ))
            .as_ptr(),
        );
    }
    pub(super) unsafe fn show_family(&mut self) {
        if !self.live_table() || self.stale() {
            return;
        }
        let Some(row) = self
            .selected_position()
            .and_then(|i| self.view.row(i))
            .filter(|r| r.key.born != 0)
        else {
            return;
        };
        let Some(snap) = self.view.snap.as_ref() else {
            return;
        };
        let view = Family::new(row, snap);
        if self.show_panel(panel::Page::Family(Box::new(view))) {
            self.family_caption();
            if !self.live_columns.io() {
                let _ = self.workers.control.send(Control::Io(true));
            }
            let _ = self.workers.control.send(Control::Refresh);
        }
    }
    pub(super) unsafe fn update_family(&mut self, s: &Snapshot) {
        if let Some(panel::Page::Family(v)) = self.panel.as_mut().map(|p| &mut p.page) {
            let count = v.members.len();
            v.update(s);
            if count != v.members.len() {
                self.family_caption();
            }
        }
    }
    pub(super) fn family_size(&self) -> usize {
        ((self.height - self.px(ROW_TOP + 78)) / self.px(ROW_HEIGHT)).max(1) as usize
    }
    pub(super) fn family_columns(&self) -> [i32; 6] {
        let end = self.page_width() - self.px(30);
        let unit = ((self.page_width() - self.px(260)) / 5).clamp(self.px(93), self.px(152));
        [
            end - unit * 5,
            end - unit * 4,
            end - unit * 3,
            end - unit * 2,
            end - unit,
            end,
        ]
    }
    pub(super) unsafe fn family_key(&mut self, key: u16) -> bool {
        let size = self.family_size();
        let Some(panel::Page::Family(v)) = self.panel.as_mut().map(|p| &mut p.page) else {
            return false;
        };
        let Some(s) = self.view.snap.as_ref() else {
            return false;
        };
        let pos = v.selected.unwrap_or(0);
        let last = v.members.len().saturating_sub(1);
        match key {
            VK_ESCAPE => self.close_panel(),
            VK_F5 => {
                let _ = self.workers.control.send(Control::Refresh);
            }
            VK_RETURN => {
                if let Some(key) = v.selection {
                    self.show_live_key(key);
                }
            }
            VK_LEFT | VK_RIGHT => {
                v.sort = (v.sort + if key == VK_LEFT { 3 } else { 1 }) % 4;
                v.rank(&s.rows);
            }
            VK_UP | VK_DOWN | VK_HOME | VK_END | VK_PRIOR | VK_NEXT => {
                let at = match key {
                    VK_UP => pos.saturating_sub(1),
                    VK_DOWN if v.selected.is_some() => (pos + 1).min(last),
                    VK_END => last,
                    VK_PRIOR => pos.saturating_sub(size),
                    VK_NEXT => (pos + size).min(last),
                    _ => 0,
                };
                v.select(at, &s.rows);
            }
            _ => return false,
        }
        InvalidateRect(self.h, null(), 0);
        true
    }
    pub(super) unsafe fn family_click(&mut self, pt: POINT, double: bool) {
        if (self.px(55)..self.px(98)).contains(&pt.y)
            && (self.page_width() - self.px(103)..self.page_width() - self.px(12)).contains(&pt.x)
        {
            self.close_panel();
            return;
        }
        let size = self.family_size();
        let edges = self.family_columns();
        let start = self.px(ROW_TOP);
        let step = self.px(ROW_HEIGHT);
        let left = self.px(18);
        let width = self.page_width() - 2 * left;
        let x = pt.x - left;
        if !(0..width).contains(&x) {
            return;
        }
        let sort = if (self.px(103)..self.px(199)).contains(&pt.y) {
            Some(((x * 4) / width) as usize)
        } else if (self.px(209)..start).contains(&pt.y) {
            edges[1..]
                .windows(2)
                .position(|w| (w[0]..w[1]).contains(&pt.x))
        } else {
            None
        };
        let jump = (self.height - self.px(70)..self.height - self.px(36)).contains(&pt.y)
            && pt.x > self.page_width() - self.px(158);
        let Some(panel::Page::Family(v)) = self.panel.as_mut().map(|p| &mut p.page) else {
            return;
        };
        let Some(s) = self.view.snap.as_ref() else {
            return;
        };
        if let Some(i) = sort {
            v.sort = i;
            v.rank(&s.rows);
        } else if jump {
            self.family_key(VK_RETURN);
            return;
        } else if (start..start + step * size as i32).contains(&pt.y) {
            let i = v.first(size) + ((pt.y - start) / step) as usize;
            if i >= v.members.len() {
                return;
            }
            if double && v.selected == Some(i) {
                self.family_key(VK_RETURN);
                return;
            }
            v.select(i, &s.rows);
        }
        InvalidateRect(self.h, null(), 0);
    }
}
