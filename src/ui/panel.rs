use super::*;

pub(super) enum Page {
    Image(Box<image_info::ImageInfo>),
    Threads(Box<threads::Inspector>),
    Family(Box<family::Family>),
    Windows(Box<window_list::Windows>),
    Apps(Box<app_history::History>),
    Users(Box<users::Users>),
    Gpu(Box<performance::Gpu>),
    Scheduling(Box<performance::Scheduling>),
    History(Option<Instant>),
    File(Box<files::Lookup>),
    Network(Box<network::Network>),
    Catalog(Box<catalog::Catalog>),
}

pub(super) struct Panel {
    pub page: Page,
    selection: Option<Identity>,
    anchor: Option<Identity>,
    focus_edit: bool,
    visible: Vec<HWND>,
    pub(super) rebuild_on_return: bool,
}

impl Page {
    fn independent(&self) -> bool {
        matches!(
            self,
            Self::Threads(_)
                | Self::Network(_)
                | Self::Windows(_)
                | Self::Catalog(_)
                | Self::Gpu(_)
                | Self::Scheduling(_)
                | Self::Image(_)
        )
    }
}
impl App {
    pub(super) fn independent_panel(&self) -> bool {
        self.panel.as_ref().is_some_and(|p| p.page.independent())
    }
    pub(super) fn cursor(&self) -> Option<Instant> {
        match &self.panel.as_ref()?.page {
            Page::History(at) => *at,
            _ => None,
        }
    }

    pub(super) fn set_cursor(&mut self, at: Option<Instant>) {
        if let Some(Panel {
            page: Page::History(selected),
            ..
        }) = &mut self.panel
        {
            *selected = at;
        }
    }

    pub(super) fn is_live_key(&self, key: Key) -> bool {
        !self.stale()
            && key.born != 0
            && self
                .view
                .snap
                .as_ref()
                .is_some_and(|s| s.rows.iter().any(|r| r.key == key))
    }

    pub(super) unsafe fn show_panel(&mut self, page: Page) -> bool {
        if self.busy
            || self.paused
            || self.watch.is_some()
            || self.review.is_some()
            || self.panel.is_some()
        {
            return false;
        }
        let top = send(self.list, LVM_GETTOPINDEX, 0, 0) as usize;
        let visible = self
            .controls
            .iter()
            .copied()
            .filter(|&h| {
                !h.is_null()
                    && !self.nav_control(h)
                    && h != self.c(OPTIONS)
                    && GetWindowLongW(h, GWL_STYLE) as u32 & WS_VISIBLE != 0
            })
            .collect::<Vec<_>>();
        let review = Panel {
            page,
            selection: self.selected_id(),
            anchor: self.view.identity(top),
            focus_edit: GetFocus() == self.edit,
            visible,
            rebuild_on_return: false,
        };
        for &h in &review.visible {
            ShowWindow(h, SW_HIDE);
        }
        self.panel = Some(review);
        if self.pace == Pace::Manual {
            self.schedule();
        } else {
            self.sync_window_checks();
        }

        self.notice = None;
        SetWindowTextW(
            self.h,
            if self.family().is_some() {
                w!("Pulse — Family usage")
            } else if self.threads().is_some() {
                w!("Pulse — Threads and waits")
            } else if self.windows().is_some() {
                w!("Pulse — Windows")
            } else if self.app_history().is_some() {
                w!("Pulse — App history")
            } else if self.users().is_some() {
                w!("Pulse — Users")
            } else if self.image_info().is_some() {
                w!("Pulse — File information")
            } else if self.gpu().is_some() {
                w!("Pulse — GPU")
            } else if self.scheduling().is_some() {
                w!("Pulse — CPU scheduling")
            } else if let Some(c) = self.catalog() {
                if c.services() {
                    w!("Pulse — Services")
                } else {
                    w!("Pulse — Startup apps")
                }
            } else if self.network().is_some() {
                w!("Pulse — Network")
            } else if self.file_lookup().is_some() {
                w!("Pulse — File in use")
            } else {
                w!("Pulse — CPU history")
            },
        );
        self.layout();
        self.focus_page();
        true
    }

    pub(super) unsafe fn close_panel(&mut self) {
        self.dismiss_panel(true);
    }

    pub(super) unsafe fn dismiss_panel(&mut self, resume: bool) {
        self.hide_command();
        let Some(saved) = self.panel.take() else {
            return;
        };
        if matches!(saved.page, Page::Family(_)) && !self.live_columns.io() {
            let _ = self.workers.control.send(Control::Io(false));
        }
        if resume {
            if self.manual_table() {
                self.schedule();
            } else {
                self.sync_window_checks();
            }
        }
        if saved.rebuild_on_return {
            self.view.rebuild();
        }
        let search = match &saved.page {
            Page::Windows(v) => Some(&v.saved_search),
            Page::Catalog(c) => Some(&c.saved_search),
            Page::Apps(view) => Some(&view.saved_search),
            _ => None,
        };
        if let Some(search) = search {
            ShowWindow(self.edit, SW_HIDE);
            ShowWindow(self.c(CLEAR), SW_HIDE);
            SetWindowTextW(self.edit, wide(search).as_ptr());
            send(
                self.edit,
                EM_SETCUEBANNER,
                1,
                w!("Search name, PID or filter   ·   Ctrl+F") as isize,
            );
            self.update_control_style();
            self.notice = None;
        }
        if resume && saved.page.independent() && !self.manual_table() {
            self.schedule();
            let _ = self.workers.control.send(Control::Refresh);
        }
        ShowWindow(self.c(BACK), SW_HIDE);
        SetWindowTextW(self.h, w!("Pulse — Task Manager"));
        self.layout();
        for h in saved.visible {
            ShowWindow(h, SW_SHOWNA);
        }
        self.nav_visibility();
        self.restore_list(saved.selection, saved.anchor, saved.focus_edit);
    }

    pub(super) unsafe fn show_live_key(&mut self, key: Key) {
        if !self.is_live_key(key) {
            return;
        }
        self.close_panel();
        SetWindowTextW(self.edit, w!(""));
        self.read_search();
        self.rebuild(Update::Mode(Mode::Tree, Some(key)));
        SetFocus(self.list);
    }
}
