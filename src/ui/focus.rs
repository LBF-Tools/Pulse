use super::*;
use crate::watch::{History, Reading, SystemHistory};

pub(super) enum Target {
    Process { key: Key, history: History },
    System(SystemHistory),
}

pub(super) struct Monitor {
    pub target: Target,
    pub name: String,
    focus: HWND,
    pub compact: bool,
    selection: Option<Identity>,
    anchor: Option<Identity>,
    pub stopped: Option<&'static str>,
    pending: bool,
    placement: WINDOWPLACEMENT,
    visible: Vec<HWND>,
}

impl App {
    pub(super) unsafe fn watch_reply(
        &mut self,
        key: Key,
        token: u64,
        result: Result<Reading, &'static str>,
    ) {
        if token != self.watch_token {
            return;
        }
        if let Some(w) = &mut self.watch {
            let Target::Process {
                key: expected,
                history,
            } = &mut w.target
            else {
                return;
            };
            if *expected != key {
                return;
            }
            w.pending = false;
            match result {
                Ok(sample) => history.push(sample),
                Err(msg) => {
                    w.stopped = Some(msg);
                    SetWindowTextW(
                        self.h,
                        wide(&format!(
                            "Pulse — Watch stopped — {} (PID {})",
                            w.name, key.pid
                        ))
                        .as_ptr(),
                    );
                }
            }
            return;
        }
        self.busy = false;
        if self.stale() || self.active() != Some(key) {
            return;
        }
        let sample = match result {
            Ok(r) => r,
            Err(msg) => {
                self.note(msg);
                return;
            }
        };
        let Some(row) = self.selected_position().and_then(|i| self.view.row(i)) else {
            return;
        };
        let name = row.name.clone();
        let mut history = History::default();
        history.push(sample);
        self.enter_monitor(name, Target::Process { key, history });
    }

    pub(super) fn system_history(&self) -> Option<&SystemHistory> {
        match &self.watch.as_ref()?.target {
            Target::System(history) => Some(history),
            _ => None,
        }
    }

    pub(super) fn traffic_mut(&mut self) -> Option<&mut crate::watch::traffic::History> {
        match &mut self.watch.as_mut()?.target {
            Target::System(history) => history.traffic.as_deref_mut(),
            _ => None,
        }
    }

    pub(super) fn processor_charts_mut(&mut self) -> Option<&mut crate::watch::cpus::History> {
        match &mut self.watch.as_mut()?.target {
            Target::System(history) => history.processors.as_deref_mut(),
            _ => None,
        }
    }

    pub(super) unsafe fn system_page(&mut self, id: usize) {
        let Some(Monitor {
            target: Target::System(history),
            pending,
            ..
        }) = &mut self.watch
        else {
            if self.watch.is_none() && !self.busy && !self.paused {
                self.enter_monitor(
                    "System monitor".into(),
                    Target::System(SystemHistory {
                        processors: (id == PROCESSORS).then(Box::default),
                        traffic: (id == TRAFFIC).then(Box::default),
                        memory: (id == MEMORY_VIEW).then(Box::default),
                        ..Default::default()
                    }),
                );
                self.poll_watch();
            }
            return;
        };
        self.watch_token = self.watch_token.wrapping_add(1);
        *pending = false;
        let traffic = history.traffic.take().is_some();
        if traffic {
            self.workers.request(Request::StopTraffic);
        }
        let grid = history.processors.take().is_some();
        let memory = history.memory.take().is_some();
        if id == MEMORY_VIEW && !memory {
            history.memory = Some(Box::default());
            history.points.clear();
            history.latest = None;
        } else if id == TRAFFIC && !traffic {
            history.traffic = Some(Box::default());
            history.points.clear();
            history.latest = None;
        } else if id == PROCESSORS && !grid {
            history.processors = Some(Box::default());
        }
        self.mark_navigation();
        self.poll_watch();
        InvalidateRect(self.h, null(), 0);
    }

    pub(super) fn memory_reply(
        &mut self,
        token: u64,
        at: Instant,
        sample: Option<crate::watch::memory::Sample>,
    ) {
        if token != self.watch_token || self.paused {
            return;
        }
        if let Some(Monitor {
            target: Target::System(history),
            pending,
            ..
        }) = &mut self.watch
        {
            if let Some(h) = history.memory.as_mut() {
                *pending = false;
                h.push(at, sample);
            }
        }
    }

    pub(super) fn traffic_reply(&mut self, token: u64, sample: crate::watch::traffic::Sample) {
        if token != self.watch_token || self.paused {
            return;
        }
        if let Some(Monitor {
            target: Target::System(history),
            pending,
            ..
        }) = &mut self.watch
        {
            if let Some(h) = history.traffic.as_mut() {
                *pending = false;
                h.push(sample);
            }
        }
    }

    pub(super) fn refresh_monitor(&mut self) {
        if let Some(Monitor {
            target: Target::System(history),
            pending,
            ..
        }) = &mut self.watch
        {
            if let Some(g) = history.processors.as_mut() {
                g.reload = true;
            }
            if history.traffic.is_some() {
                // Invalidate any in-flight reading before starting a new baseline.
                self.watch_token = self.watch_token.wrapping_add(1);
                *pending = false;
                self.workers.request(Request::StopTraffic);
                history.traffic = Some(Box::default());
            }
        }
        self.poll_watch();
    }

    pub(super) fn system_reply(
        &mut self,
        token: u64,
        at: Instant,
        sample: crate::collect::SystemSample,
        cores: Option<crate::watch::cpus::Batch>,
    ) {
        if token != self.watch_token || self.paused {
            return;
        }
        if let Some(Monitor {
            target: Target::System(history),
            pending,
            ..
        }) = &mut self.watch
        {
            *pending = false;
            history.push(at, sample);
            if let Some(graphs) = &mut history.processors {
                graphs.receive(at, cores);
            }
        }
    }

    pub(super) fn compact_watch(&self) -> bool {
        self.watch.as_ref().is_some_and(|w| w.compact)
    }
    pub(super) unsafe fn focus_page(&self) {
        let back = self.nav_page().is_none();
        ShowWindow(self.c(BACK), if back { SW_SHOWNA } else { SW_HIDE });
        SetFocus(if back { self.c(BACK) } else { self.h });
    }
    unsafe fn enter_monitor(&mut self, name: String, target: Target) {
        let focus = GetFocus();
        let compact = matches!(target, Target::Process { .. }) || IsWindowVisible(self.h) == 0;
        let selection = self.selected_id();
        let anchor = self
            .view
            .identity(send(self.list, LVM_GETTOPINDEX, 0, 0) as usize);
        let mut placement = WINDOWPLACEMENT {
            length: size_of::<WINDOWPLACEMENT>() as u32,
            ..Default::default()
        };
        if GetWindowPlacement(self.h, &mut placement) == 0 {
            self.note("Window placement unavailable.");
            return;
        }
        // Direct monitor startup happens before the parent window is shown.
        // Preserve the child visibility flags and a normal return placement.
        if IsWindowVisible(self.h) == 0 {
            placement.showCmd = SW_SHOWNORMAL as u32;
        }
        let visible: Vec<_> = self
            .controls
            .iter()
            .copied()
            .filter(|&h| {
                !h.is_null()
                    && !self.nav_control(h)
                    && GetWindowLongW(h, GWL_STYLE) as u32 & WS_VISIBLE != 0
            })
            .collect();
        for &h in &visible {
            if h != self.c(OPTIONS) {
                ShowWindow(h, SW_HIDE);
            }
        }
        let title = match &target {
            Target::Process { key, .. } => format!("Pulse — Watching {name} (PID {})", key.pid),
            Target::System(_) => format!("Pulse — {name}"),
        };
        self.watch_token = self.watch_token.wrapping_add(1);
        if compact {
            if let Some(log) = self.app_log.as_mut() {
                // Compact monitors suspend process sampling. Never charge the gap.
                log.at = None;
            }
            self.spikes.clear();
            self.clear_exits();
        }
        self.watch = Some(Monitor {
            compact,
            selection,
            anchor,
            target,
            focus,
            name,
            stopped: None,
            pending: false,
            placement,
            visible,
        });
        self.schedule();
        self.notice = None;
        SetWindowTextW(self.h, wide(&title).as_ptr());
        if compact {
            if IsZoomed(self.h) != 0 {
                ShowWindow(self.h, SW_RESTORE);
            }
            let large = self
                .system_history()
                .is_some_and(|h| h.processors.is_some() || h.memory.is_some());
            SetWindowPos(
                self.h,
                null_mut(),
                0,
                0,
                self.px(if large { 760 } else { 560 }),
                self.px(if large { 510 } else { 370 }),
                SWP_NOZORDER | SWP_NOMOVE | SWP_NOACTIVATE,
            );
        }
        self.layout();
        self.focus_page();
        SetTimer(self.h, 1, 1000, None);
    }

    pub(super) unsafe fn layout_watch(&self) {
        let p = |n| self.px(n);
        for (id, x, width) in [(BACK, p(12), p(110)), (OPTIONS, self.width - p(62), p(48))] {
            SetWindowPos(
                self.c(id),
                null_mut(),
                x,
                p(9),
                width,
                p(30),
                SWP_NOZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS,
            );
        }
        InvalidateRect(self.h, null(), 0);
    }

    // The full Windows performance counters cost considerably more than
    // the overview's aggregate RAM reading. Skip one 1 s timer tick on
    // this page, with room for timer jitter. Explicit refresh bypasses it.
    pub(super) fn watch_tick(&mut self) {
        if self
            .system_history()
            .and_then(|h| h.memory.as_deref())
            .and_then(|h| h.points.back())
            .is_some_and(|p| p.0.elapsed() < Duration::from_millis(1500))
        {
            return;
        }
        self.poll_watch();
    }

    fn poll_watch(&mut self) {
        let Some(w) = &mut self.watch else {
            return;
        };
        if self.paused || w.pending || w.stopped.is_some() {
            return;
        }
        let (last, request) = match &w.target {
            Target::Process { key, history } => (
                history.points.last().map(|(r, _)| r.at),
                Request::Watch(*key, self.watch_token),
            ),
            Target::System(history) => {
                if let Some(h) = &history.memory {
                    (
                        h.points.back().map(|p| p.0),
                        Request::Memory(self.watch_token),
                    )
                } else if let Some(h) = &history.traffic {
                    (
                        h.points.back().map(|p| p.0),
                        Request::Traffic(self.watch_token),
                    )
                } else {
                    (
                        history.points.last().map(|p| p.0),
                        Request::System(
                            self.watch_token,
                            history.processors.as_ref().map(|g| g.cached_count()),
                        ),
                    )
                }
            }
        };
        if last.is_some_and(|at| at.elapsed() < Duration::from_millis(150)) {
            return;
        }
        w.pending = true;
        self.workers.request(request);
    }

    pub(super) fn watch_pause(&mut self, pause: bool) {
        if let Some(w) = &mut self.watch {
            self.watch_token = self.watch_token.wrapping_add(1);
            w.pending = false;
            if let Target::System(h) = &mut w.target {
                if h.traffic.is_some() {
                    self.workers.request(Request::StopTraffic);
                    h.traffic = Some(Box::default());
                }
            }
            if !pause && w.stopped.is_none() {
                match &mut w.target {
                    Target::Process { history, .. } => history.points.clear(),
                    Target::System(history) => {
                        history.points.clear();
                        history.latest = None;
                        if let Some(m) = history.memory.as_deref_mut() {
                            *m = Default::default();
                        }
                        if let Some(graphs) = history.processors.as_deref_mut() {
                            graphs.reset();
                        }
                    }
                }
                self.poll_watch();
            }
        }
    }

    pub(super) unsafe fn leave_watch(&mut self) {
        self.dismiss_watch(true);
    }

    pub(super) unsafe fn dismiss_watch(&mut self, resume: bool) {
        let Some(w) = self.watch.take() else {
            return;
        };
        if matches!(&w.target,Target::System(history) if history.traffic.is_some()) {
            self.workers.request(Request::StopTraffic);
        }
        self.watch_token = self.watch_token.wrapping_add(1);
        if w.compact {
            self.error = true;
            self.history.clear();
            self.workers.sample.lock().unwrap().take();
        }
        ShowWindow(self.c(BACK), SW_HIDE);
        SetWindowTextW(self.h, w!("Pulse — Task Manager"));
        if w.compact {
            SetWindowPlacement(self.h, &w.placement);
        }
        self.layout();
        for child in w.visible {
            ShowWindow(child, SW_SHOWNA);
        }
        self.nav_visibility();
        if resume {
            self.schedule();
        }
        self.restore_list(w.selection, w.anchor, w.focus == self.edit);
        if resume && !w.compact && !self.manual_table() {
            let _ = self.workers.control.send(Control::Refresh);
        }
    }
}
