use super::*;
use crate::sessions::{self, Session, Usage};
use std::sync::Arc;

#[derive(Default)]
pub(super) struct Users {
    pub names: Vec<Session>,
    pub rows: Vec<Usage>,
    pub unknown: usize,
    pub selected: usize,
    pub unavailable: bool,
    pub pending: Option<Arc<()>>,
    last: Option<Instant>,
}
impl Users {
    pub fn first(&self, size: usize) -> usize {
        self.selected / size * size
    }
    fn update(&mut self, snapshot: &Snapshot) {
        let id = self.rows.get(self.selected).map(|r| r.id);
        (self.rows, self.unknown) = sessions::summarize(&snapshot.rows, &self.names);
        self.selected = id
            .and_then(|id| self.rows.iter().position(|u| u.id == id))
            .unwrap_or_default();
    }
}

#[cfg(test)]
#[test]
fn session_selection_survives_reordering_and_paging() {
    let snapshot = Snapshot {
        rows: vec![],
        cpu: None,
        ram: None,
        at: Instant::now(),
        fallback: false,
    };
    let mut users = Users {
        names: (1..=12)
            .map(|id| Session {
                id,
                user: "Test".into(),
                state: "Active",
            })
            .collect(),
        ..Default::default()
    };
    users.update(&snapshot);
    users.selected = 9;
    assert_eq!(users.first(3), 9);
    users.names.remove(0);
    users.update(&snapshot);
    assert_eq!(users.rows[users.selected].id, 10);
    assert_eq!(users.first(3), 6);
    users.names.clear();
    users.update(&snapshot);
    assert_eq!(users.selected, 0);
    assert!(users.rows.is_empty());
}

impl App {
    pub(super) fn users(&self) -> Option<&Users> {
        match &self.panel.as_ref()?.page {
            panel::Page::Users(view) => Some(view),
            _ => None,
        }
    }
    pub(super) fn users_size(&self) -> usize {
        ((self.height - self.px(316)) / self.px(58)).max(1) as usize
    }
    pub(super) fn user_leaders_y(&self, users: &Users) -> i32 {
        let size = self.users_size();
        let visible = (users.rows.len() - users.first(size)).min(size);
        self.px(170) + self.px(58) * visible as i32
    }
    pub(super) fn user_leader_at(&self, pt: POINT) -> Option<Key> {
        let users = self.users()?;
        let top = self.user_leaders_y(users);
        if !(top..top + self.px(76)).contains(&pt.y) || self.stale() {
            return None;
        }
        let current = users.rows.get(users.selected)?;
        let index = if (self.px(18)..self.page_width() / 2 - self.px(6)).contains(&pt.x) {
            current.top_cpu?
        } else if (self.page_width() / 2 + self.px(6)..self.page_width() - self.px(18))
            .contains(&pt.x)
        {
            current.top_memory?
        } else {
            return None;
        };
        let row = self.view.snap.as_ref()?.rows.get(index)?;
        (row.key.born != 0).then_some(row.key)
    }
    pub(super) unsafe fn show_users(&mut self) {
        let mut users = Users::default();
        if let Some(snapshot) = &self.view.snap {
            users.update(snapshot);
        }
        if self.show_panel(panel::Page::Users(Box::new(users))) {
            self.poll_users(true);
        }
    }
    pub(super) fn poll_users(&mut self, force: bool) {
        let Some(panel::Page::Users(users)) = self.panel.as_mut().map(|p| &mut p.page) else {
            return;
        };
        if self.paused
            || users.pending.is_some()
            || (!force
                && users
                    .last
                    .is_some_and(|t| t.elapsed() < Duration::from_secs(5)))
        {
            return;
        }
        let token = Arc::new(());
        self.workers
            .request(Request::Sessions(Arc::downgrade(&token)));
        users.pending = Some(token);
    }
    pub(super) fn users_reply(&mut self, token: Arc<()>, names: Option<Vec<Session>>) {
        if let Some(panel::Page::Users(users)) = self.panel.as_mut().map(|p| &mut p.page) {
            if users
                .pending
                .as_ref()
                .is_some_and(|id| Arc::ptr_eq(id, &token))
            {
                users.pending = None;
                users.last = Some(Instant::now());
                users.unavailable = names.is_none();
                users.names = names.unwrap_or_default();
                if let Some(s) = &self.view.snap {
                    users.update(s);
                }
            }
        }
    }
    pub(super) fn update_users(&mut self, snapshot: &Snapshot) {
        if let Some(panel::Page::Users(users)) = self.panel.as_mut().map(|p| &mut p.page) {
            users.update(snapshot);
        }
    }
    pub(super) unsafe fn users_key(&mut self, key: u16) -> bool {
        let size = self.users_size();
        let stale = self.stale();
        let Some(panel::Page::Users(users)) = self.panel.as_mut().map(|p| &mut p.page) else {
            return false;
        };
        let last = users.rows.len().saturating_sub(1);
        match key {
            VK_ESCAPE => self.close_panel(),
            VK_F5 => {
                self.poll_users(true);
                let _ = self.workers.control.send(Control::Refresh);
            }
            VK_RETURN => {
                if let Some(session) = users
                    .rows
                    .get(users.selected)
                    .filter(|r| r.count > 0 && !stale)
                {
                    let query = format!("session:{}", session.id);
                    self.close_panel();
                    if self.view.mode != Mode::List {
                        self.rebuild(Update::Mode(Mode::List, None));
                    }
                    self.set_search(&query);
                }
            }
            VK_UP => users.selected = users.selected.saturating_sub(1),
            VK_DOWN => users.selected = (users.selected + 1).min(last),
            VK_HOME => users.selected = 0,
            VK_END => users.selected = last,
            VK_PRIOR => users.selected = users.selected.saturating_sub(size),
            VK_NEXT => users.selected = (users.selected + size).min(last),
            _ => return false,
        }
        InvalidateRect(self.h, null(), 0);
        true
    }
    pub(super) unsafe fn users_click(&mut self, pt: POINT) {
        if (self.px(54)..self.px(104)).contains(&pt.y) && pt.x >= self.page_width() - self.px(136) {
            self.users_key(VK_F5);
            return;
        }
        if let Some(key) = self.user_leader_at(pt) {
            self.show_live_key(key);
            return;
        }
        let open = pt.x >= self.page_width() - self.px(60);
        let y = pt.y - self.px(158);
        let size = self.users_size();
        if y < 0
            || y >= self.px(58) * size as i32
            || pt.x < self.px(18)
            || pt.x >= self.page_width() - self.px(18)
        {
            return;
        }
        let index = y / self.px(58);
        if let Some(panel::Page::Users(users)) = self.panel.as_mut().map(|p| &mut p.page) {
            let at = users.first(size) + index as usize;
            if at < users.rows.len() {
                users.selected = at;
                if open {
                    self.users_key(VK_RETURN);
                } else {
                    InvalidateRect(self.h, null(), 0);
                }
            }
        }
    }
}
