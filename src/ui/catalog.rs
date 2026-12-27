use super::*;
use crate::catalog::{Entry, Inventory, Kind, Source};
use std::sync::Arc;

pub(super) struct Catalog {
    pub kind: Kind,
    pub data: Inventory,
    pub saved_search: String,
    pub query: String,
    pub tab: usize,
    pub visible: Vec<usize>,
    pub counts: [usize; 4],
    pub selected: usize,
    pub pending: Option<Arc<Kind>>,
    pub jump: Option<Arc<(String, Key)>>,
    verified_at: Option<Instant>,
    pub last: Option<Instant>,
    pub hold: bool,
    pub manual: bool,
}
impl Catalog {
    fn new(kind: Kind, saved_search: String) -> Self {
        Self {
            kind,
            data: Inventory::default(),
            saved_search,
            query: String::new(),
            tab: 0,
            visible: Vec::new(),
            counts: [0; 4],
            selected: 0,
            pending: None,
            jump: None,
            verified_at: None,
            last: None,
            hold: false,
            manual: false,
        }
    }
    pub fn services(&self) -> bool {
        self.kind == Kind::Services
    }
    pub fn tabs(&self) -> &'static [&'static str] {
        if self.services() {
            &["All", "Running", "Stopped", "Other"]
        } else {
            &["All", "My account", "All users"]
        }
    }
    pub fn current(&self) -> Option<&Entry> {
        self.data.rows.get(*self.visible.get(self.selected)?)
    }
    fn filter(&mut self) {
        self.visible.clear();
        self.counts.fill(0);
        let q = &self.query;
        let pid = if self.services() {
            q.strip_prefix("pid:")
                .unwrap_or(q)
                .trim()
                .parse::<u32>()
                .ok()
        } else {
            None
        };
        for (i, r) in self.data.rows.iter().enumerate() {
            let matches = if let Some(pid) = pid {
                pid > 0 && pid == r.pid
            } else {
                q.is_empty()
                    || r.name.to_lowercase().contains(q)
                    || r.detail.to_lowercase().contains(q)
                    || r.label().to_lowercase().contains(q)
            };
            if !matches {
                continue;
            }
            self.counts[0] += 1;
            self.counts[r.tab()] += 1;
            if self.tab == 0 || self.tab == r.tab() {
                self.visible.push(i);
            }
        }
        self.selected = 0;
    }
    fn receive(&mut self, token: Arc<Kind>, data: Inventory) -> bool {
        if !self
            .pending
            .as_ref()
            .is_some_and(|id| Arc::ptr_eq(id, &token))
        {
            return false;
        }
        self.pending = None;
        let first = self.last.replace(Instant::now()).is_none();
        if self.data == data {
            return first || self.manual;
        }
        let old_pos = self.selected;
        let old_index = self.visible.get(old_pos).copied();
        let old = std::mem::replace(&mut self.data, data);
        self.filter();
        self.selected = old_index
            .and_then(|index| {
                self.visible
                    .iter()
                    .position(|&i| self.data.rows[i].same(&old.rows[index]))
            })
            .unwrap_or_else(|| old_pos.min(self.visible.len().saturating_sub(1)));
        true
    }
}
impl App {
    pub(super) fn catalog(&self) -> Option<&Catalog> {
        match &self.panel.as_ref()?.page {
            panel::Page::Catalog(c) => Some(c),
            _ => None,
        }
    }
    pub(super) fn catalog_mut(&mut self) -> Option<&mut Catalog> {
        match &mut self.panel.as_mut()?.page {
            panel::Page::Catalog(c) => Some(c),
            _ => None,
        }
    }
    pub(super) fn catalog_page(&self) -> usize {
        ((self.height - self.px(318)) / self.px(34)).max(1) as usize
    }
    pub(super) unsafe fn show_catalog(&mut self, kind: Kind, query: &str) {
        if !self.live_table() {
            return;
        }
        let c = Catalog::new(kind, text(self.edit));
        if !self.show_panel(panel::Page::Catalog(Box::new(c))) {
            return;
        }
        self.schedule();
        self.update_control_style();
        send(
            self.edit,
            EM_SETCUEBANNER,
            1,
            if kind == Kind::Services {
                w!("Search services or PID")
            } else {
                w!("Search startup apps")
            } as isize,
        );
        SetWindowTextW(self.edit, wide(query).as_ptr());
        ShowWindow(self.edit, SW_SHOWNA);
        self.catalog_search();
        SetFocus(self.edit);
        send(self.edit, EM_SETSEL, 0, -1);
        self.poll_catalog(true);
    }
    pub(super) unsafe fn layout_panel_search(&self) {
        let p = |v| self.px(v);
        let r = self.search_box();
        for (id, x, y, width, height) in [
            (
                SEARCH,
                r.left + p(10),
                p(66),
                r.right - r.left - p(45),
                p(22),
            ),
            (CLEAR, r.right - p(34), p(62), p(30), p(30)),
        ] {
            SetWindowPos(
                self.c(id),
                null_mut(),
                x + self.nav_width(),
                y,
                width,
                height,
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS,
            );
        }
    }
    unsafe fn catalog_search(&mut self) {
        let value = text(self.edit);
        ShowWindow(
            self.c(CLEAR),
            if value.is_empty() { SW_HIDE } else { SW_SHOWNA },
        );
        if let Some(c) = self.catalog_mut() {
            c.query = value.trim().to_lowercase();
            c.jump = None;
            c.filter();
        }
        self.notice = None;
        InvalidateRect(self.h, null(), 0);
        InvalidateRect(self.edit, null(), 0);
    }
    pub(super) fn poll_catalog(&mut self, force: bool) {
        if self.paused {
            return;
        }
        let Some(c) = self.catalog_mut() else {
            return;
        };
        if c.pending.is_some()
            || (!force
                && (!c.services()
                    || c.hold
                    || c.last
                        .is_some_and(|at| at.elapsed() < Duration::from_millis(4750))))
        {
            return;
        }
        let id = Arc::new(c.kind);
        let request = Request::Catalog(Arc::downgrade(&id));
        c.pending = Some(id);
        c.manual = force;
        self.workers.request(request);
    }
    pub(super) fn catalog_reply(&mut self, token: Arc<Kind>, data: Inventory) -> bool {
        self.catalog_mut().is_some_and(|c| c.receive(token, data))
    }
    pub(super) unsafe fn host_reply(
        &mut self,
        id: Arc<(String, Key)>,
        result: Result<(), &'static str>,
    ) {
        let Some(c) = self.catalog_mut() else {
            return;
        };
        if !c
            .jump
            .as_ref()
            .is_some_and(|pending| Arc::ptr_eq(pending, &id))
        {
            return;
        }
        if let Err(message) = result {
            c.jump = None;
            self.note(message);
            return;
        }
        // Bracket QueryServiceStatusEx with two process samples. This works
        // for protected system hosts without opening the process for access.
        c.verified_at = Some(Instant::now());
        let _ = self.workers.control.send(Control::Refresh);
    }
    pub(super) unsafe fn finish_host_jump(&mut self, started: Instant) {
        let Some(c) = self.catalog_mut() else {
            return;
        };
        if !c.verified_at.is_some_and(|at| started >= at) {
            return;
        }
        c.verified_at = None;
        let Some(id) = c.jump.take() else {
            return;
        };
        if !c
            .current()
            .is_some_and(|r| r.detail == id.0 && r.pid == id.1.pid)
        {
            return;
        }
        if self.is_live_key(id.1) {
            self.show_live_key(id.1);
        } else {
            self.note("Host is no longer available. Refresh and retry.");
            self.sync();
        }
    }
    pub(super) unsafe fn catalog_command(&mut self, cmd: usize) {
        match cmd {
            SEARCH => return self.catalog_search(),
            CLEAR => {
                SetWindowTextW(self.edit, w!(""));
                SetFocus(self.edit);
                return self.catalog_search();
            }
            CAT_REFRESH => self.poll_catalog(true),
            CAT_HOLD => {
                if let Some(c) = self.catalog_mut().filter(|c| c.services()) {
                    c.hold = !c.hold;
                    if c.hold {
                        c.pending = None;
                    } else {
                        self.poll_catalog(true);
                    }
                }
            }
            CAT_SETTINGS if !self.busy && self.catalog().is_some_and(|c| !c.services()) => {
                self.busy = true;
                self.workers.request(Request::StartupApps);
            }
            CAT_COPY => {
                if let Some(s) = self
                    .catalog()
                    .and_then(Catalog::current)
                    .map(Entry::copy_text)
                {
                    self.copy(&s, "Entry copied.");
                }
            }
            CAT_SHOW if !self.busy => {
                let Some(row) = self.catalog().and_then(Catalog::current) else {
                    return;
                };
                if row.source == Source::Folder {
                    let path = row.detail.clone();
                    self.busy = true;
                    self.workers.request(Request::ShowStartupItem(path));
                } else if row.pid != 0 {
                    let key = self
                        .view
                        .snap
                        .as_ref()
                        .and_then(|s| {
                            s.rows
                                .iter()
                                .find(|r| r.key.pid == row.pid && r.key.born != 0)
                        })
                        .map(|r| r.key);
                    if let Some(key) = key {
                        let id = Arc::new((row.detail.clone(), key));
                        let c = self.catalog_mut().unwrap();
                        c.verified_at = None;
                        c.jump = Some(id.clone());
                        self.workers
                            .request(Request::ServiceHost(Arc::downgrade(&id)));
                    } else {
                        self.note("Host is missing from the process list. Refresh and retry.");
                        let _ = self.workers.control.send(Control::Refresh);
                    }
                }
            }
            _ => return,
        }
        InvalidateRect(self.h, null(), 0);
    }
    pub(super) unsafe fn catalog_click(&mut self, pt: POINT) {
        let Some(c) = self.catalog() else {
            return;
        };
        let (w, h) = (self.page_width(), self.height);
        let (x, y) = (pt.x, pt.y);
        let p = |n| self.px(n);
        let page = self.catalog_page();
        let start = c.selected / page * page;
        if PtInRect(&self.search_box(), pt) != 0 {
            SetFocus(self.edit);
            return;
        }
        if (p(55)..p(99)).contains(&y) && (w - p(238)..w - p(18)).contains(&x) {
            self.catalog_command(if x < w - p(139) {
                CAT_REFRESH
            } else if c.services() {
                CAT_HOLD
            } else {
                CAT_SETTINGS
            });
        } else if (p(107)..p(147)).contains(&y) && (p(18)..w - p(18)).contains(&x) {
            let tab = (x - p(18)) * c.tabs().len() as i32 / (w - p(36));
            let c = self.catalog_mut().unwrap();
            c.tab = tab as usize;
            c.jump = None;
            c.filter();
        } else if (h - p(135)..h - p(100)).contains(&y) && x >= w - p(215) && x < w - p(18) {
            if x < w - p(110) && start > 0 {
                self.catalog_key(VK_PRIOR, false);
            } else if x >= w - p(110) && start + page < c.visible.len() {
                self.catalog_key(VK_NEXT, false);
            }
        } else if (h - p(99)..h - p(40)).contains(&y) && (w - p(212)..w - p(18)).contains(&x) {
            if let Some(row) = c.current() {
                if row.pid == 0 && row.source != Source::Folder {
                    if x >= w - p(90) {
                        self.catalog_command(CAT_COPY);
                    }
                } else {
                    self.catalog_command(if x < w - p(150) { CAT_COPY } else { CAT_SHOW });
                }
            }
        } else if x >= p(18) && x < w - p(18) && y >= p(181) {
            let off = ((y - p(181)) / p(34)) as usize;
            if off < page && start + off < c.visible.len() {
                let c = self.catalog_mut().unwrap();
                c.selected = start + off;
                c.jump = None;
                SetFocus(self.h);
            }
        }
        InvalidateRect(self.h, null(), 0);
    }
    pub(super) unsafe fn catalog_key(&mut self, key: u16, ctrl: bool) -> bool {
        let page = self.catalog_page();
        let search = self.edit;
        let editing = GetFocus() == self.edit;
        let button = GetFocus() == self.c(OPTIONS)
            || GetFocus() == self.c(BACK)
            || GetFocus() == self.c(CLEAR);
        let Some(c) = self.catalog_mut() else {
            return false;
        };
        let last = c.visible.len().saturating_sub(1);
        match key {
            VK_ESCAPE if GetWindowTextLengthW(search) > 0 => self.catalog_command(CLEAR),
            VK_ESCAPE => self.close_panel(),
            VK_S if ctrl && c.services() => self.close_panel(),
            VK_B if ctrl && !c.services() => self.close_panel(),
            VK_F if ctrl => {
                SetFocus(self.edit);
                send(self.edit, EM_SETSEL, 0, -1);
            }
            VK_A if ctrl && editing => {
                send(self.edit, EM_SETSEL, 0, -1);
            }
            VK_C if ctrl && (!editing || GetKeyState(VK_SHIFT as i32) < 0) => {
                self.catalog_command(CAT_COPY)
            }
            VK_RETURN if !button => self.catalog_command(CAT_SHOW),
            VK_F5 => self.catalog_command(CAT_REFRESH),
            VK_SPACE if !editing && !button && c.services() => self.catalog_command(CAT_HOLD),
            VK_LEFT | VK_RIGHT if !editing => {
                let n = c.tabs().len();
                c.tab = (c.tab + if key == VK_LEFT { n - 1 } else { 1 }) % n;
                c.jump = None;
                c.filter();
            }
            VK_DOWN | VK_UP | VK_NEXT | VK_PRIOR | VK_HOME | VK_END => {
                if editing && matches!(key, VK_HOME | VK_END) {
                    return false;
                }
                c.jump = None;
                c.selected = match key {
                    VK_HOME => 0,
                    VK_END => last,
                    VK_UP => c.selected.saturating_sub(1),
                    VK_PRIOR => c.selected.saturating_sub(page),
                    VK_NEXT => (c.selected + page).min(last),
                    _ if editing => c.selected,
                    _ => (c.selected + 1).min(last),
                };
                SetFocus(self.h);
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
    use windows_sys::Win32::System::Services::{SERVICE_RUNNING, SERVICE_STOPPED};
    fn service(name: &str, pid: u32) -> Entry {
        Entry {
            name: name.into(),
            detail: format!("{name}Svc"),
            source: Source::Service(if pid == 0 {
                SERVICE_STOPPED
            } else {
                SERVICE_RUNNING
            }),
            pid,
            user: false,
        }
    }
    fn update(c: &mut Catalog, rows: Vec<Entry>) -> bool {
        let token = Arc::new(c.kind);
        c.pending = Some(token.clone());
        c.receive(token, Inventory { rows, issue: None })
    }
    #[test]
    fn service_filters_and_selection_survive_state_changes() {
        let mut c = Catalog::new(Kind::Services, String::new());
        let rows = || {
            vec![
                service("One", 123),
                service("Two", 1234),
                service("Three", 0),
            ]
        };
        assert!(update(&mut c, rows()));
        assert!(!update(&mut c, rows()));
        assert_eq!(c.counts, [3, 2, 1, 0]);
        c.query = "pid:123".into();
        c.filter();
        assert_eq!(c.visible, [0]);
        c.query = "osvc".into();
        c.filter();
        assert_eq!(c.visible, [1]);
        c.query.clear();
        c.filter();
        c.selected = 1;
        assert!(update(&mut c, vec![service("Two", 0), service("One", 123)]));
        assert_eq!(c.current().unwrap().detail, "TwoSvc");
        c.tab = 2;
        c.filter();
        assert_eq!(c.visible, [0]);
    }
    #[test]
    fn startup_scope_and_stale_replies() {
        let mut c = Catalog::new(Kind::Startup, String::new());
        let item = |user| Entry {
            name: "Sample".into(),
            detail: "Program 123".into(),
            user,
            pid: 0,
            source: Source::Run,
        };
        c.query = "123".into();
        assert!(update(&mut c, vec![item(true), item(false)]));
        assert_eq!(c.counts, [2, 1, 1, 0]);
        c.tab = 2;
        c.filter();
        assert_eq!(c.visible, [1]);
        c.pending = Some(Arc::new(Kind::Startup));
        assert!(!c.receive(Arc::new(Kind::Startup), Inventory::default()));
        assert_eq!(c.current().unwrap().scope(), "All users");
    }
}
