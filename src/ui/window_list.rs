use super::*;
use crate::desktops::{Target, Window};
use std::sync::Arc;

pub(super) const TABS: [&str; 3] = ["All windows", "Minimized", "Not responding"];

pub(super) struct Entry {
    pub window: Window,
    pub process: String,
    search: String,
}

#[derive(Default)]
pub(super) struct Windows {
    pub saved_search: String,
    pub owner: Option<(Key, String)>,
    pub rows: Vec<Entry>,
    pub visible: Vec<usize>,
    query: String,
    pub selected: Option<usize>,
    pub tab: usize,
    pub totals: [usize; 3],
    pub pending: Option<Arc<()>>,
    pub last: Option<Instant>,
    pub unavailable: bool,
    pub lost: bool,
}
impl Windows {
    pub fn current(&self) -> Option<&Entry> {
        self.rows.get(*self.visible.get(self.selected?)?)
    }
    pub fn first(&self, size: usize) -> usize {
        self.selected.unwrap_or(0) / size * size
    }
    fn filter(&mut self, keep: Option<Target>) {
        self.visible.clear();
        self.totals = [0; 3];
        self.selected = None;
        for (i, e) in self.rows.iter().enumerate() {
            if self
                .owner
                .as_ref()
                .is_some_and(|(key, _)| *key != e.window.target.owner)
            {
                continue;
            }
            if !self
                .query
                .split_whitespace()
                .all(|word| e.search.contains(word))
            {
                continue;
            }
            let flags = [true, e.window.minimized, e.window.hung];
            for (count, yes) in self.totals.iter_mut().zip(flags) {
                *count += usize::from(yes);
            }
            if flags[self.tab] {
                if Some(e.window.target) == keep {
                    self.selected = Some(self.visible.len());
                }
                self.visible.push(i);
            }
        }
        if keep.is_some() {
            self.lost = self.selected.is_none();
        }
        if !self.lost && self.selected.is_none() && !self.visible.is_empty() {
            self.selected = Some(0);
        }
    }
    fn reset_filter(&mut self) {
        self.lost = false;
        self.filter(None);
    }
    fn update(&mut self, data: Option<Vec<Window>>, snap: Option<&Snapshot>) {
        let keep = self.current().map(|e| e.window.target);
        self.pending = None;
        self.last = Some(Instant::now());
        self.unavailable = data.is_none();
        self.rows = data
            .unwrap_or_default()
            .into_iter()
            .map(|window| {
                let key = window.target.owner;
                let name = snap
                    .and_then(|s| s.rows.iter().find(|r| r.key == key && key.born != 0))
                    .map_or("—", |r| r.name.as_str());
                let search = format!("{} {} {}", window.title, name, key.pid).to_lowercase();
                Entry {
                    window,
                    process: name.to_owned(),
                    search,
                }
            })
            .collect();
        // Changes in Z order and document titles should not shuffle the list.
        self.rows.sort_unstable_by(|a, b| {
            a.process
                .cmp(&b.process)
                .then_with(|| a.window.target.handle.cmp(&b.window.target.handle))
        });
        self.filter(keep);
    }
}

impl App {
    pub(super) fn windows(&self) -> Option<&Windows> {
        match &self.panel.as_ref()?.page {
            panel::Page::Windows(v) => Some(v),
            _ => None,
        }
    }
    fn windows_mut(&mut self) -> Option<&mut Windows> {
        match &mut self.panel.as_mut()?.page {
            panel::Page::Windows(v) => Some(v),
            _ => None,
        }
    }
    pub(super) fn window_page_size(&self) -> usize {
        ((self.height - self.px(313)) / self.px(38)).max(1) as usize
    }
    pub(super) unsafe fn show_windows(&mut self, owner: Option<Key>) {
        let owner = if let Some(key) = owner {
            let Some(row) = self
                .view
                .snap
                .as_ref()
                .and_then(|s| s.rows.iter().find(|r| r.key == key && r.actionable()))
            else {
                return;
            };
            Some((key, row.name.clone()))
        } else {
            None
        };
        let page = Windows {
            owner,
            saved_search: text(self.edit),
            ..Default::default()
        };
        if !self.show_panel(panel::Page::Windows(Box::new(page))) {
            return;
        }
        self.schedule();
        self.update_control_style();
        self.set_search_hint(w!("Search title, app or PID"));
        SetWindowTextW(self.edit, w!(""));
        ShowWindow(self.edit, SW_SHOWNA);
        ShowWindow(self.c(CLEAR), SW_HIDE);
        SetFocus(self.edit);
        self.poll_windows(true);
    }
    pub(super) fn poll_windows(&mut self, force: bool) {
        if self.paused {
            return;
        }
        let Some(v) = self.windows_mut() else {
            return;
        };
        if v.pending.is_some()
            || (!force && v.last.is_some_and(|t| t.elapsed() < Duration::from_secs(3)))
        {
            return;
        }
        let token = Arc::new(());
        v.pending = Some(token.clone());
        self.workers
            .request(Request::Windows(Arc::downgrade(&token)));
    }
    pub(super) fn pause_windows(&mut self, pause: bool) {
        if let Some(v) = self.windows_mut() {
            if pause {
                v.pending = None;
                v.rows.clear();
                v.visible.clear();
                v.selected = None;
                v.totals = [0; 3];
                v.last = None;
                v.lost = false;
            } else {
                self.poll_windows(true);
            }
        }
    }
    pub(super) fn windows_reply(&mut self, id: Arc<()>, data: Option<Vec<Window>>) -> bool {
        let Some(panel::Page::Windows(v)) = self.panel.as_mut().map(|p| &mut p.page) else {
            return false;
        };
        if self.paused || !v.pending.as_ref().is_some_and(|p| Arc::ptr_eq(p, &id)) {
            return false;
        }
        v.update(data, self.view.snap.as_ref());
        true
    }
    pub(super) unsafe fn window_action(&mut self, id: usize) {
        if self.paused {
            return;
        }
        self.notice = None;
        match id {
            CLEAR_OWNER => {
                if let Some(v) = self.windows_mut() {
                    v.owner = None;
                    v.reset_filter();
                }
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
                if let Some(v) = self.windows_mut() {
                    v.query = value.trim().to_lowercase();
                    v.reset_filter();
                }
                InvalidateRect(self.edit, null(), 0);
            }
            PERF_REFRESH => {
                self.poll_windows(true);
                let _ = self.workers.control.send(Control::Refresh);
            }
            SWITCH_WINDOW | SHOW_TREE => {
                let Some(row) = self.windows().and_then(Windows::current) else {
                    return;
                };
                let t = row.window.target;
                if t.owner.born == 0 || (id == SWITCH_WINDOW && row.window.hung) {
                    return;
                }
                if id == SHOW_TREE {
                    if self.is_live_key(t.owner) && t.valid() {
                        self.show_live_key(t.owner);
                        return;
                    }
                    self.note("Process unavailable. Press F5 and try again.");
                } else if let Err(message) = t.activate() {
                    self.note(message);
                }
                self.poll_windows(true);
            }
            _ => return,
        }
        InvalidateRect(self.h, null(), 0);
    }
    pub(super) unsafe fn window_key(&mut self, key: u16, ctrl: bool, source: HWND) -> bool {
        // Use the control that received the key, as in the process table.
        // Focus can change between delivery and dispatch during a restore.
        let editing = source == self.edit;
        let size = self.window_page_size();
        match key {
            VK_ESCAPE if GetWindowTextLengthW(self.edit) > 0 => self.window_action(CLEAR),
            VK_ESCAPE => self.close_panel(),
            VK_F if ctrl => {
                SetFocus(self.edit);
                send(self.edit, EM_SETSEL, 0, -1);
            }
            VK_A if ctrl && editing => {
                send(self.edit, EM_SETSEL, 0, -1);
            }
            VK_T if ctrl => self.window_action(SHOW_TREE),
            VK_F5 => self.window_action(PERF_REFRESH),
            VK_RETURN if editing || source == self.h => self.window_action(SWITCH_WINDOW),
            VK_HOME | VK_END | VK_LEFT | VK_RIGHT if editing => return false,
            VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN | VK_PRIOR | VK_NEXT | VK_HOME | VK_END => {
                if let Some(v) = self.windows_mut() {
                    if matches!(key, VK_LEFT | VK_RIGHT) {
                        v.tab = (v.tab + if key == VK_LEFT { 2 } else { 1 }) % 3;
                        v.reset_filter();
                    } else if !v.visible.is_empty() {
                        let last = v.visible.len() - 1;
                        let pos = v.selected.unwrap_or(0);
                        v.selected = Some(match key {
                            VK_HOME => 0,
                            VK_END => last,
                            VK_PRIOR => pos.saturating_sub(size),
                            VK_NEXT => (pos + size).min(last),
                            VK_UP => pos.saturating_sub(1),
                            _ if editing || v.selected.is_none() => pos,
                            _ => (pos + 1).min(last),
                        });
                        v.lost = false;
                    }
                }
                SetFocus(self.h);
            }
            _ => return false,
        }
        InvalidateRect(self.h, null(), 0);
        true
    }
    pub(super) fn owner_chip(&self) -> RECT {
        let right = self.page_width() - self.px(78);
        RECT {
            left: right - self.px(312),
            top: self.px(7),
            right,
            bottom: self.px(39),
        }
    }
    fn window_row_at(&self, pt: POINT) -> Option<usize> {
        let v = self.windows()?;
        let size = self.window_page_size();
        let line = (pt.y - self.px(181)).div_euclid(self.px(38));
        if !(self.px(18)..self.page_width() - self.px(18)).contains(&pt.x)
            || !(0..size as i32).contains(&line)
        {
            return None;
        }
        let pos = v.first(size) + line as usize;
        (pos < v.visible.len()).then_some(pos)
    }
    pub(super) unsafe fn window_context(&mut self, coords: isize) -> Option<POINT> {
        let v = self.windows()?;
        if self.paused {
            return None;
        }
        let mut point = POINT::default();
        if coords == -1 {
            let line = v.selected? % self.window_page_size();
            point.x = self.nav_width() + self.px(54);
            point.y = self.px(208) + self.px(38) * line as i32;
            if ClientToScreen(self.h, &mut point) == 0 {
                return None;
            }
        } else {
            point.x = coords as i16 as i32;
            point.y = (coords >> 16) as i16 as i32;
            let mut local = point;
            if ScreenToClient(self.h, &mut local) == 0 || !self.page_point(&mut local) {
                return None;
            }
            let pos = self.window_row_at(local)?;
            let v = self.windows_mut()?;
            v.selected = Some(pos);
            v.lost = false;
            self.notice = None;
            SetFocus(self.h);
            InvalidateRect(self.h, null(), 0);
        }
        Some(point)
    }
    pub(super) unsafe fn window_click(&mut self, pt: POINT, double: bool) {
        let p = |v| self.px(v);
        let (x, y, w, h) = (pt.x, pt.y, self.page_width(), self.height);
        let size = self.window_page_size();
        if self.windows().is_some_and(|v| v.owner.is_some())
            && PtInRect(&self.owner_chip(), pt) != 0
        {
            return self.window_action(CLEAR_OWNER);
        }
        if PtInRect(&self.search_box(), pt) != 0 {
            SetFocus(self.edit);
            return;
        }
        if !(p(18)..w - p(18)).contains(&x) {
            return;
        }
        if (p(55)..p(99)).contains(&y) && x > w - p(127) {
            return self.window_action(PERF_REFRESH);
        }
        if (h - p(91)..h - p(53)).contains(&y) && x >= w - p(284) {
            if (w - p(149)..w - p(144)).contains(&x) {
                return;
            }
            return self.window_action(if x >= w - p(144) {
                SWITCH_WINDOW
            } else {
                SHOW_TREE
            });
        }
        if (h - p(132)..h - p(100)).contains(&y) && x >= w - p(188) {
            let previous = x < w - p(100);
            if let Some(v) = self.windows() {
                let first = v.first(size);
                if (previous && first > 0) || (!previous && first + size < v.visible.len()) {
                    self.window_key(if previous { VK_PRIOR } else { VK_NEXT }, false, self.h);
                }
            }
            return;
        }
        let tab = (p(108)..p(146))
            .contains(&y)
            .then(|| ((x - p(18)) * 3 / (w - p(36))) as usize);
        let hit = self.window_row_at(pt);
        if let Some(v) = self.windows_mut() {
            if let Some(tab) = tab {
                v.tab = tab;
                v.reset_filter();
            } else if let Some(pos) = hit {
                // A refresh between clicks may have moved or removed the original row.
                if double && v.selected == Some(pos) {
                    return self.window_action(SWITCH_WINDOW);
                }
                v.selected = Some(pos);
                v.lost = false;
            } else {
                return;
            }
        }
        SetFocus(self.h);
        InvalidateRect(self.h, null(), 0);
    }
}

pub(super) fn selected(app: &App) -> Option<(Target, String)> {
    let e = app.windows()?.current()?;
    Some((e.window.target, e.window.title.clone()))
}

pub(super) fn closable(app: &App) -> bool {
    !app.busy
        && !app.paused
        && app.windows().and_then(Windows::current).is_some_and(|e| {
            let key = e.window.target.owner;
            !e.window.hung
                && key.born != 0
                && key.pid > 4
                && key.pid != std::process::id()
                && e.window.title.encode_utf16().count() < 1023
        })
}

pub(super) unsafe fn confirm_close(h: HWND) {
    let Some((target, title, process)) = APP.with(|s| {
        let state = s.try_borrow().ok()?;
        let app = state.as_ref()?;
        if !closable(app) {
            return None;
        }
        let e = app.windows()?.current()?;
        Some((e.window.target, e.window.title.clone(), e.process.clone()))
    }) else {
        return;
    };
    let label = title.replace(['\r', '\n', '\t'], " ");
    let message=format!("Request a normal close for this window?\n\n{label}\n{process}  ·  PID {}\n\nSave your work first. The app decides whether to close other windows or exit.",target.owner.pid);
    if MessageBoxW(
        h,
        wide(&message).as_ptr(),
        w!("Pulse — Close window"),
        MB_OKCANCEL | MB_DEFBUTTON2 | MB_ICONWARNING,
    ) != IDOK
    {
        return;
    }
    APP.with(|s| {
        let mut state = s.borrow_mut();
        let Some(app) = state.as_mut() else {
            return;
        };
        if !closable(app)
            || !app
                .windows()
                .and_then(Windows::current)
                .is_some_and(|e| e.window.target == target && e.window.title == title)
        {
            app.note("Window changed. No request sent.");
        } else {
            app.busy = true;
            app.note("Requesting close…");
            app.workers.request(Request::Close(target, title));
        }
        InvalidateRect(h, null(), 0);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    fn example(handle: usize, born: u64, title: &str) -> Window {
        Window {
            target: Target {
                handle,
                thread: 12,
                owner: Key { pid: 304, born },
            },
            title: title.to_owned(),
            minimized: handle == 2,
            hung: handle == 3,
        }
    }

    #[test]
    fn owner_scope_rejects_reused_pids_and_unverified_owners() {
        let mut v = Windows {
            owner: Some((Key { pid: 304, born: 10 }, "app.exe".into())),
            ..Default::default()
        };
        v.update(
            Some(vec![
                example(1, 10, "Original"),
                example(2, 20, "Replacement"),
                example(3, 0, "Unknown"),
            ]),
            None,
        );
        assert_eq!(v.totals, [1, 0, 0]);
        assert_eq!(v.current().unwrap().window.title, "Original");
        v.update(Some(vec![example(2, 20, "Replacement")]), None);
        assert_eq!(v.totals, [0; 3]);
        assert!(v.current().is_none());
        v.owner = None;
        v.reset_filter();
        assert_eq!(v.totals, [1, 1, 0]);
    }
    #[test]
    fn title_changes_and_new_windows_keep_the_same_selection() {
        let mut v = Windows::default();
        v.update(
            Some(vec![example(3, 10, "Copy"), example(2, 10, "Copy")]),
            None,
        );
        v.selected = Some(1);
        v.update(
            Some(vec![
                example(1, 10, "First"),
                example(3, 10, "Saved"),
                example(2, 10, "Copy"),
            ]),
            None,
        );
        assert_eq!(v.selected, Some(2));
        assert_eq!(v.current().unwrap().window.title, "Saved");
    }
    #[test]
    fn reused_process_or_thread_cannot_inherit_selection() {
        let mut v = Windows::default();
        v.update(Some(vec![example(1, 10, "Report")]), None);
        v.update(Some(vec![example(1, 20, "Report")]), None);
        assert!(v.lost && v.current().is_none());
        v.update(Some(vec![example(1, 20, "Report")]), None);
        assert!(v.current().is_none());
        v.reset_filter();
        assert!(v.current().is_some());
        let mut other = example(1, 20, "Report");
        other.target.thread = 13;
        v.update(Some(vec![other]), None);
        assert!(v.lost && v.current().is_none());
    }
    #[test]
    fn search_counts_match_across_status_filters() {
        let mut v = Windows {
            query: "304  draft".into(),
            ..Windows::default()
        };
        v.update(
            Some(vec![
                example(1, 10, "Saved"),
                example(2, 10, "Draft"),
                example(3, 10, "DRAFT"),
            ]),
            None,
        );
        assert_eq!(v.totals, [2, 1, 1]);
        v.tab = 1;
        v.reset_filter();
        assert!(v.current().unwrap().window.minimized);
        v.tab = 2;
        v.reset_filter();
        assert!(v.current().unwrap().window.hung);
        v.update(None, None);
        assert!(v.unavailable && v.current().is_none());
    }
}
