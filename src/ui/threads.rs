use super::*;
use crate::actions::threads::{Report, Scan, Thread};
use std::sync::Arc;

pub(super) struct Inspector {
    pub key: Arc<Key>,
    pub name: String,
    pub result: Option<Report>,
    pub selected: usize,
    pub offset: usize,
    pub waiting: bool,
    pub order: Vec<usize>,
    prior: Option<(u32, u64)>,
}
impl Inspector {
    pub fn scan(&self) -> Option<&Scan> {
        self.result.as_ref()?.as_ref().ok()
    }
    pub fn current(&self) -> Option<&Thread> {
        self.scan()?.rows.get(*self.order.get(self.selected)?)
    }
    fn project(&mut self) {
        self.order.clear();
        if let Some(Ok(scan)) = &self.result {
            self.order.extend(
                scan.rows
                    .iter()
                    .enumerate()
                    .filter(|(_, r)| !self.waiting || r.wait.blocked || r.wait.cycle)
                    .map(|(i, _)| i),
            );
            self.selected = self
                .prior
                .take()
                .and_then(|key| {
                    self.order
                        .iter()
                        .position(|&i| (scan.rows[i].id, scan.rows[i].born) == key)
                })
                .unwrap_or_default();
        }
        self.offset = 0;
    }
}
#[cfg(test)]
#[test]
fn thread_selection_requires_the_same_instance_after_refresh() {
    let make = |id, born, blocked| {
        let mut row = Thread {
            id,
            born,
            ..Default::default()
        };
        row.wait.blocked = blocked;
        row
    };
    let mut view = Inspector {
        key: Arc::new(Key { pid: 44, born: 6 }),
        name: "test".into(),
        result: Some(Ok(Scan {
            rows: vec![make(10, 5, false), make(20, 8, true), make(30, 7, false)],
            total: 3,
            at: String::new(),
        })),
        selected: 0,
        offset: 3,
        waiting: false,
        order: vec![],
        prior: Some((20, 8)),
    };
    view.project();
    assert_eq!((view.selected, view.offset), (1, 0));
    view.prior = Some((20, 6));
    view.project();
    assert_eq!(view.selected, 0);
    view.waiting = true;
    view.project();
    assert_eq!(view.order, [1]);
    assert_eq!(view.current().unwrap().id, 20);
}
impl App {
    pub(super) fn threads(&self) -> Option<&Inspector> {
        match &self.panel.as_ref()?.page {
            panel::Page::Threads(v) => Some(v),
            _ => None,
        }
    }
    fn threads_mut(&mut self) -> Option<&mut Inspector> {
        match &mut self.panel.as_mut()?.page {
            panel::Page::Threads(v) => Some(v),
            _ => None,
        }
    }
    pub(super) fn thread_page(&self) -> usize {
        ((self.height - self.px(318)) / self.px(35)).max(1) as usize
    }
    pub(super) unsafe fn show_threads(&mut self) {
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
        let key = Arc::new(row.key);
        let view = Inspector {
            key: key.clone(),
            name: row.name.clone(),
            result: None,
            selected: 0,
            offset: 0,
            waiting: false,
            order: vec![],
            prior: None,
        };
        if self.show_panel(panel::Page::Threads(Box::new(view))) {
            self.schedule();
            self.workers.request(Request::Threads(Arc::downgrade(&key)));
            self.sync();
        }
    }
    pub(super) fn thread_reply(&mut self, id: Arc<Key>, result: Report) {
        if let Some(v) = self.threads_mut().filter(|v| Arc::ptr_eq(&v.key, &id)) {
            v.result = Some(result);
            v.project();
        }
    }
    pub(super) unsafe fn refresh_threads(&mut self) {
        if self.paused {
            return;
        }
        let Some(v) = self.threads_mut() else { return };
        if v.result.is_none() {
            return;
        }
        v.prior = v.current().map(|r| (r.id, r.born));
        v.key = Arc::new(*v.key);
        v.result = None;
        v.order.clear();
        let token = Arc::downgrade(&v.key);
        self.workers.request(Request::Threads(token));
        InvalidateRect(self.h, null(), 0);
    }
    pub(super) unsafe fn thread_pause(&mut self, pause: bool) {
        if let Some(v) = self.threads_mut() {
            if pause {
                v.key = Arc::new(*v.key);
                v.result = Some(Err("Paused"));
                v.order.clear();
            } else {
                self.refresh_threads();
            }
        }
    }
    pub(super) unsafe fn thread_click(&mut self, pt: POINT) {
        let p = |v| self.px(v);
        let (w, h) = (self.width, self.height);
        if (p(55)..p(97)).contains(&pt.y) && pt.x >= w - p(151) {
            self.refresh_threads();
            return;
        }
        if (p(106)..p(149)).contains(&pt.y) && pt.x >= w - p(175) {
            self.thread_key(VK_SPACE);
            return;
        }
        if (h - p(117)..h - p(77)).contains(&pt.y) && pt.x > w - p(114) {
            self.thread_key(if pt.x > w - p(65) { VK_RIGHT } else { VK_LEFT });
            return;
        }
        let size = self.thread_page();
        let row = (pt.y - p(187)).div_euclid(p(35));
        if (0..size as i32).contains(&row) {
            if let Some(v) = self.threads_mut() {
                let pos = v.selected / size * size + row as usize;
                if pos < v.order.len() {
                    v.selected = pos;
                    v.offset = 0;
                }
            }
            SetFocus(self.h);
            InvalidateRect(self.h, null(), 0);
        }
    }
    pub(super) unsafe fn thread_key(&mut self, key: u16) -> bool {
        let size = self.thread_page();
        let Some(v) = self.threads_mut() else {
            return false;
        };
        let last = v.order.len().saturating_sub(1);
        match key {
            VK_ESCAPE => self.close_panel(),
            VK_F5 => self.refresh_threads(),
            VK_SPACE => {
                v.waiting = !v.waiting;
                v.project();
                SetFocus(self.h);
            }
            VK_LEFT => v.offset = v.offset.saturating_sub(3),
            VK_RIGHT => {
                if v.current()
                    .is_some_and(|r| v.offset + 3 < r.wait.steps.len())
                {
                    v.offset += 3;
                }
            }
            VK_HOME | VK_END | VK_UP | VK_DOWN | VK_PRIOR | VK_NEXT => {
                v.selected = match key {
                    VK_HOME => 0,
                    VK_END => last,
                    VK_UP => v.selected.saturating_sub(1),
                    VK_DOWN => (v.selected + 1).min(last),
                    VK_PRIOR => v.selected.saturating_sub(size),
                    _ => (v.selected + size).min(last),
                };
                v.offset = 0;
                SetFocus(self.h);
            }
            _ => return false,
        }
        InvalidateRect(self.h, null(), 0);
        true
    }
}
