use super::*;
use crate::network::{Endpoint, Kind, Outcome, Snapshot};
use std::sync::Arc;

pub(super) const TABS: [&str; 4] = ["All", "Connections", "Listening", "UDP"];
pub(super) struct Network {
    pub key: Key,
    pub name: String,
    pub result: Snapshot,
    pub error: Option<&'static str>,
    pub hold: bool,
    pub tab: usize,
    pub selected: usize,
    pub pending: Option<Arc<Key>>,
    pub manual: bool,
    pub last: Option<Instant>,
    counts: [usize; 4],
}
impl Network {
    fn new(key: Key, name: String) -> Self {
        Self {
            key,
            name,
            result: Snapshot::default(),
            error: None,
            hold: false,
            tab: 0,
            selected: 0,
            pending: None,
            manual: false,
            last: None,
            counts: [0; 4],
        }
    }
    pub fn count(&self, tab: usize) -> usize {
        self.counts[tab]
    }
    pub fn entries(&self) -> &[Endpoint] {
        let start = if self.tab == 0 {
            0
        } else {
            self.counts[1..self.tab].iter().sum()
        };
        &self.result.rows[start..start + self.count(self.tab)]
    }
    pub fn current(&self) -> Option<&Endpoint> {
        self.entries().get(self.selected)
    }
    fn receive(&mut self, token: Arc<Key>, outcome: Outcome) -> bool {
        if !self
            .pending
            .as_ref()
            .is_some_and(|id| Arc::ptr_eq(id, &token))
        {
            return false;
        }
        self.pending = None;
        let first = self.last.replace(Instant::now()).is_none();
        if !self.manual
            && !first
            && self.error.is_none()
            && outcome.as_ref().is_ok_and(|s| *s == self.result)
        {
            return false;
        }
        let old = self.current().copied();
        self.error = outcome.as_ref().err().copied();
        self.result = outcome.unwrap_or_default();
        let data = &self.result.rows;
        // The worker sorted by kind, so each tab is a contiguous slice.
        let connected = data.partition_point(|r| r.kind == Kind::Connection);
        let tcp = data.partition_point(|r| r.kind != Kind::Udp);
        self.counts = [data.len(), connected, tcp - connected, data.len() - tcp];
        self.selected = old
            .and_then(|selected| {
                self.entries()
                    .iter()
                    .position(|row| row.same_socket(&selected))
            })
            .unwrap_or_else(|| self.selected.min(self.entries().len().saturating_sub(1)));
        true
    }
}

impl App {
    pub(super) fn network(&self) -> Option<&Network> {
        match &self.panel.as_ref()?.page {
            panel::Page::Network(n) => Some(n),
            _ => None,
        }
    }
    pub(super) fn network_mut(&mut self) -> Option<&mut Network> {
        match &mut self.panel.as_mut()?.page {
            panel::Page::Network(n) => Some(n),
            _ => None,
        }
    }
    pub(super) unsafe fn show_network(&mut self) {
        if !self.live_table() || self.stale() {
            return;
        }
        let Some(row) = self
            .selected_position()
            .and_then(|pos| self.view.row(pos))
            .filter(|r| r.key.born != 0)
        else {
            return;
        };
        let n = Network::new(row.key, row.name.clone());
        if self.show_panel(panel::Page::Network(Box::new(n))) {
            self.schedule();
            self.poll_network(true);
        }
    }
    pub(super) fn poll_network(&mut self, force: bool) {
        if self.paused {
            return;
        }
        let Some(n) = self.network_mut() else {
            return;
        };
        if n.pending.is_some()
            || (!force
                && (n.hold
                    || n.error.is_some()
                    || n.last
                        .is_some_and(|t| t.elapsed() < Duration::from_millis(1750))))
        {
            return;
        }
        let key = Arc::new(n.key);
        let request = Request::Network(Arc::downgrade(&key));
        n.manual = force;
        n.pending = Some(key);
        self.workers.request(request);
    }
    pub(super) fn network_reply(&mut self, token: Arc<Key>, result: Outcome) -> bool {
        self.network_mut().is_some_and(|n| n.receive(token, result))
    }
    pub(super) fn network_page(&self) -> usize {
        ((self.height - self.px(324)) / self.px(34)).max(1) as usize
    }
    pub(super) unsafe fn network_click(&mut self, pt: POINT) {
        let Some(n) = self.network() else {
            return;
        };
        let p = |v| self.px(v);
        let w = self.width;
        let h = self.height;
        let (x, y) = (pt.x, pt.y);
        let page = self.network_page();
        let key = if (p(55)..p(99)).contains(&y) && (w - p(232)..w - p(18)).contains(&x) {
            if x < w - p(124) {
                VK_F5
            } else {
                VK_SPACE
            }
        } else if (p(107)..p(147)).contains(&y) && (p(18)..w - p(18)).contains(&x) {
            VK_1 + ((x - p(18)) * 4 / (w - p(36))).min(3) as u16
        } else if (h - p(141)..h - p(105)).contains(&y) && (w - p(215)..w - p(18)).contains(&x) {
            let start = n.selected / page * page;
            if x < w - p(110) && start > 0 {
                VK_PRIOR
            } else if x >= w - p(110) && start + page < n.entries().len() {
                VK_NEXT
            } else {
                return;
            }
        } else if (h - p(103)..h - p(38)).contains(&y) && x > w - p(114) {
            VK_C
        } else if x >= p(18) && x < w - p(18) && y >= p(181) {
            let offset = ((y - p(181)) / p(34)) as usize;
            let position = n.selected / page * page + offset;
            if offset < page && position < n.entries().len() {
                self.network_mut().unwrap().selected = position;
                InvalidateRect(self.h, null(), 0);
            }
            return;
        } else {
            return;
        };
        self.network_key(key, key == VK_C);
    }
    pub(super) unsafe fn network_key(&mut self, key: u16, ctrl: bool) -> bool {
        let page = self.network_page();
        let Some(n) = self.network_mut() else {
            return false;
        };
        let last = n.entries().len().saturating_sub(1);
        match key {
            VK_ESCAPE => self.close_panel(),
            VK_N if ctrl => self.close_panel(),
            VK_SPACE => {
                n.hold = !n.hold;
                if n.hold {
                    n.pending = None;
                } else {
                    self.poll_network(true);
                }
            }
            VK_F5 => self.poll_network(true),
            VK_C if ctrl => {
                if let Some(row) = n.current().copied() {
                    self.copy(&row.copy_text(), "Endpoint copied.");
                }
            }
            VK_1..=VK_4 | VK_LEFT | VK_RIGHT => {
                n.tab = match key {
                    VK_LEFT => (n.tab + 3) % 4,
                    VK_RIGHT => (n.tab + 1) % 4,
                    _ => (key - VK_1) as usize,
                };
                n.selected = 0;
            }
            VK_HOME => n.selected = 0,
            VK_END => n.selected = last,
            VK_UP | VK_PRIOR => {
                n.selected = n
                    .selected
                    .saturating_sub(if key == VK_UP { 1 } else { page })
            }
            VK_DOWN | VK_NEXT => {
                n.selected = (n.selected + if key == VK_DOWN { 1 } else { page }).min(last)
            }
            _ => return false,
        }
        InvalidateRect(self.h, null(), 0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_endpoint_tables_repaint_only_on_first_or_manual_refresh() {
        let key = Key { pid: 1, born: 42 };
        let mut n = Network::new(key, "test".into());
        for (manual, paint) in [(false, true), (false, false), (true, true)] {
            let id = Arc::new(key);
            n.pending = Some(id.clone());
            n.manual = manual;
            assert_eq!(n.receive(id, Ok(Snapshot::default())), paint);
        }
    }
    #[test]
    fn discarded_network_request_cannot_replace_the_active_one() {
        let key = Key { pid: 1, born: 42 };
        let mut n = Network::new(key, "test".into());
        let current = Arc::new(key);
        n.pending = Some(current.clone());
        n.receive(Arc::new(key), Err("obsolete"));
        assert!(n.error.is_none() && n.pending.is_some());
        n.receive(current, Err("exited"));
        assert_eq!(n.error, Some("exited"));
        assert!(n.pending.is_none());
    }
}
