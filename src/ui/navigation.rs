use super::*;

// Native buttons retain tab focus, tooltips and accessibility names.
// The narrow-window menu uses exactly the same destinations.
pub(super) const ITEMS: [(&str, &str, usize); NAV_LAST - NAV_FIRST + 1] = [
    ("All processes", "\u{e8fd}", NAV_FIRST),
    ("Not responding", "\u{e7ba}", NAV_FIRST + 1),
    ("Pinned", "\u{e718}", PINNED),
    ("Windows", "\u{e923}", WINDOWS),
    ("App history", "\u{e81c}", APP_HISTORY),
    ("Recent exits", "\u{e823}", RECENT),
    ("Performance", "\u{e9d2}", MONITOR),
    ("CPU history", "\u{e9d9}", SPIKES),
    ("Disk and network", "\u{e968}", TRAFFIC),
    ("GPU monitor", "\u{e7f4}", GPU),
    ("Startup apps", "\u{e7e8}", STARTUP_APPS),
    ("Services", "\u{e713}", SERVICES),
    ("Users", "\u{e716}", USERS),
];
// Ctrl shortcuts use the same commands as the sidebar and the More menu.
pub(super) fn shortcut(key: u16, shift: bool) -> Option<usize> {
    Some(match (key, shift) {
        (VK_J, false) => WINDOWS,
        (VK_H, true) => APP_HISTORY,
        (VK_H, false) => RECENT,
        (VK_M, true) => TRAFFIC,
        (VK_M, false) => MONITOR,
        (VK_G, true) => GPU,
        (VK_G, false) => PROCESSORS,
        (VK_I, false) => SPIKES,
        (VK_S, false) => SERVICES,
        (VK_B, false) => STARTUP_APPS,
        (VK_U, false) => USERS,
        (VK_U, true) => MEMORY_VIEW,
        _ => return None,
    })
}

impl App {
    pub(super) fn nav_fits(&self) -> bool {
        self.width >= self.px(932)
    }
    // Only contextual inspectors and standalone monitors have a return page.
    pub(super) fn nav_page(&self) -> Option<usize> {
        use panel::Page;
        let command = if let Some(panel) = &self.panel {
            match &panel.page {
                Page::Family(_) => return Some(self.process_page()),
                Page::Windows(_) => WINDOWS,
                Page::Apps(_) => APP_HISTORY,
                Page::History(_) => SPIKES,
                Page::Gpu(g) if g.target.is_none() => GPU,
                Page::Catalog(c) => {
                    if c.services() {
                        SERVICES
                    } else {
                        STARTUP_APPS
                    }
                }
                Page::Users(_) => USERS,
                _ => return None,
            }
        } else if let Some(w) = &self.watch {
            if w.compact {
                return None;
            }
            if self.system_history()?.traffic.is_some() {
                TRAFFIC
            } else {
                MONITOR
            }
        } else if self.review.is_some() {
            RECENT
        } else {
            return Some(self.process_page());
        };
        ITEMS
            .iter()
            .position(|item| item.2 == command)
            .map(|i| NAV_FIRST + i)
    }
    fn process_page(&self) -> usize {
        match self.view.filter.as_str() {
            "is:hung" => NAV_FIRST + 1,
            "is:pinned" => PINNED,
            _ => NAV_FIRST,
        }
    }
    pub(super) unsafe fn refresh_pin_count(&self) {
        self.update_control_style();
        InvalidateRect(self.c(PINNED), null(), 0);
    }
    pub(super) fn nav_width(&self) -> i32 {
        if self.nav_page().is_none() {
            0
        } else if self.nav_fits() && !self.nav_collapsed {
            self.px(174)
        } else {
            self.px(56)
        }
    }
    pub(super) fn page_width(&self) -> i32 {
        self.width - self.nav_width()
    }
    pub(super) fn page_point(&self, pt: &mut POINT) -> bool {
        if self.panel.is_some() || self.watch.is_some() {
            pt.x -= self.nav_width();
        }
        pt.x >= 0
    }
    pub(super) unsafe fn nav_control(&self, h: HWND) -> bool {
        (NAV..=NAV_LAST).contains(&(GetDlgCtrlID(h) as usize))
    }
    pub(super) fn nav_row(&self, id: usize) -> (i32, i32) {
        let index = (id - NAV_FIRST) as i32;
        let space = self.height - self.px(64 + STATUS);
        let count = ITEMS.len() as i32;
        let gap = ((space - self.px(count * 29)) / 2).clamp(self.px(5), self.px(26));
        let step = ((space - 2 * gap) / count).min(self.px(41));
        (
            self.px(61) + step * index + gap * (i32::from(index >= 6) + i32::from(index >= 10)),
            step - self.px(2),
        )
    }
    pub(super) unsafe fn nav_visibility(&self) {
        let visible = self.nav_page().is_some();
        for id in NAV..=NAV_LAST {
            let button = self.c(id);
            if !visible && GetFocus() == button {
                SetFocus(self.edit);
            }
            if visible != (GetWindowLongW(button, GWL_STYLE) as u32 & WS_VISIBLE != 0) {
                ShowWindow(button, if visible { SW_SHOWNA } else { SW_HIDE });
            }
        }
        self.mark_navigation();
    }
    pub(super) unsafe fn mark_navigation(&self) {
        let Some(active) = self.nav_page() else {
            return;
        };
        for id in NAV_FIRST..=NAV_LAST {
            let checked = id == active;
            let h = self.c(id);
            if (send(h, BM_GETCHECK, 0, 0) != 0) != checked {
                send(h, BM_SETCHECK, usize::from(checked), 0);
                InvalidateRect(h, null(), 0);
            }
        }
    }
    // Keep arrow keys in the rail while it has keyboard focus. Moving focus
    // alone must not start a GPU query or an App history recording.
    pub(super) unsafe fn nav_key(&self, msg: &MSG) -> bool {
        if self.nav_page().is_none() || !self.nav_control(msg.hwnd) {
            return false;
        }
        let id = GetDlgCtrlID(msg.hwnd) as usize;
        let target = match msg.wParam as u16 {
            VK_UP => id.saturating_sub(1).max(NAV),
            VK_DOWN => (id + 1).min(NAV_LAST),
            VK_HOME => NAV_FIRST,
            VK_END => NAV_LAST,
            VK_RETURN | VK_SPACE => {
                if msg.lParam & (1 << 30) == 0 {
                    PostMessageW(self.h, WM_COMMAND, id, 0);
                }
                return true;
            }
            _ => return false,
        };
        SetFocus(self.c(target));
        true
    }

    pub(super) unsafe fn navigate(&mut self, id: usize) {
        let Some(active) = self.nav_page() else {
            return;
        };
        if id > PINNED
            && active == id
            && !self
                .system_history()
                .is_some_and(|h| h.processors.is_some() || h.memory.is_some())
        {
            return;
        }
        self.open_destination(ITEMS[id - NAV_FIRST].2);
    }

    pub(super) unsafe fn open_destination(&mut self, command: usize) {
        if self.busy || self.paused {
            return;
        }
        if self.system_history().is_some()
            && matches!(command, MONITOR | TRAFFIC | PROCESSORS | MEMORY_VIEW)
        {
            self.system_page(command);
            return;
        }
        // These destinations schedule their own background pace. Avoid briefly
        // waking the process list and requesting a full scan on the way there.
        let resume = !matches!(
            command,
            WINDOWS | MONITOR | TRAFFIC | PROCESSORS | MEMORY_VIEW | GPU | STARTUP_APPS | SERVICES
        );
        if self.panel.is_some() {
            self.dismiss_panel(resume);
        } else if self.review.is_some() {
            self.close_exits();
        } else if self.watch.is_some() {
            self.dismiss_watch(resume);
        }
        match command {
            NAV_FIRST => self.set_search(""),
            id if id == NAV_FIRST + 1 => self.set_search("is:hung"),
            PINNED => self.set_search("is:pinned"),
            _ => self.command(command),
        }
        // A monitor can fail to open (for example, GetWindowPlacement failed).
        if !resume && self.live_table() {
            self.schedule();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn page_shortcuts_are_distinct_from_process_actions() {
        for (key, plain, shift) in [
            (VK_U, USERS, MEMORY_VIEW),
            (VK_G, PROCESSORS, GPU),
            (VK_H, RECENT, APP_HISTORY),
            (VK_M, MONITOR, TRAFFIC),
        ] {
            assert_eq!(shortcut(key, false), Some(plain));
            assert_eq!(shortcut(key, true), Some(shift));
        }
        for (key, cmd) in [
            (VK_J, WINDOWS),
            (VK_I, SPIKES),
            (VK_S, SERVICES),
            (VK_B, STARTUP_APPS),
        ] {
            assert_eq!(shortcut(key, false), Some(cmd));
        }
        for key in [VK_P, VK_W, VK_C, VK_F, VK_L] {
            assert_eq!(shortcut(key, false), None);
            assert_eq!(shortcut(key, true), None);
        }
    }
}
