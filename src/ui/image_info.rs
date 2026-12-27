use super::*;
use std::sync::Arc;
pub(super) struct ImageInfo {
    pub key: Arc<Key>,
    pub name: String,
    pub command: Option<CommandView>,
    pub security: bool,
    pub result: Option<Result<Box<actions::image::Info>, &'static str>>,
}
impl ImageInfo {
    pub fn tab(&self) -> usize {
        if self.command.is_some() {
            COMMAND_LINE
        } else if self.security {
            FILE_SECURITY
        } else {
            FILE_DETAILS
        }
    }
    pub fn digest(&self) -> Option<&str> {
        self.result
            .as_ref()?
            .as_ref()
            .ok()?
            .security
            .as_ref()?
            .digest
            .as_deref()
    }
}
pub(super) struct CommandView {
    token: Arc<Key>,
    pub edit: HWND,
}
impl App {
    pub(super) fn command_edit(&self) -> Option<HWND> {
        Some(self.image_info()?.command.as_ref()?.edit)
    }
    pub(super) unsafe fn edit_scrollbar(edit: HWND) {
        let mut r = RECT::default();
        send(edit, EM_GETRECT, 0, ptr(&mut r));
        let lines = send(edit, EM_GETLINECOUNT, 0, 0) as i32;
        let mut font = TEXTMETRICW::default();
        let dc = GetDC(edit);
        if !dc.is_null() {
            let previous = SelectObject(dc, send(edit, WM_GETFONT, 0, 0) as HGDIOBJ);
            let measured = GetTextMetricsW(dc, &mut font) != 0;
            SelectObject(dc, previous);
            ReleaseDC(edit, dc);
            if measured {
                ShowScrollBar(
                    edit,
                    SB_VERT,
                    i32::from(lines.saturating_mul(font.tmHeight) > r.bottom - r.top),
                );
            }
        }
    }
    pub(super) unsafe fn layout_command(&self) {
        if let Some(edit) = self.command_edit() {
            send(edit, WM_SETFONT, self.fonts[0] as usize, 0);
            let p = |v| self.px(v);
            SetWindowPos(
                edit,
                null_mut(),
                p(32),
                p(160),
                (self.width - p(64)).max(1),
                (self.height - p(228)).max(1),
                SWP_NOZORDER | SWP_NOACTIVATE,
            );
            Self::edit_scrollbar(edit);
            InvalidateRect(edit, null(), 1);
        }
    }
    pub(super) unsafe fn hide_command(&mut self) {
        if let Some(panel::Page::Image(info)) = self.panel.as_mut().map(|p| &mut p.page) {
            if let Some(command) = info.command.take() {
                SetFocus(self.c(BACK));
                DestroyWindow(command.edit);
                InvalidateRect(self.h, null(), 0);
            }
        }
    }
    unsafe fn toggle_command(&mut self) {
        if self.command_edit().is_some() {
            return self.hide_command();
        }
        let Some(info) = self.image_info() else {
            return;
        };
        let token = Arc::new(*info.key);
        let edit = CreateWindowExW(
            0,
            w!("EDIT"),
            w!("Reading command line…"),
            WS_CHILD
                | WS_TABSTOP
                | WS_VSCROLL
                | (ES_LEFT | ES_MULTILINE | ES_READONLY | ES_AUTOVSCROLL | ES_NOHIDESEL) as u32,
            0,
            0,
            0,
            0,
            self.h,
            COMMAND_TEXT as HMENU,
            GetModuleHandleW(null()),
            null(),
        );
        if edit.is_null() {
            self.note("Could not display command line.");
            return;
        }
        if let Some(panel::Page::Image(info)) = self.panel.as_mut().map(|p| &mut p.page) {
            info.command = Some(CommandView {
                token: token.clone(),
                edit,
            });
        }
        self.notice = None;
        self.layout_command();
        ShowWindow(edit, SW_SHOWNA);
        SetFocus(edit);
        self.workers
            .request(Request::Command(Arc::downgrade(&token)));
        InvalidateRect(self.h, null(), 0);
    }
    pub(super) unsafe fn command_reply(
        &self,
        token: Arc<Key>,
        result: Result<String, &'static str>,
    ) {
        if let Some(view) = self
            .image_info()
            .and_then(|i| i.command.as_ref())
            .filter(|v| Arc::ptr_eq(&v.token, &token))
        {
            let text = match result.as_ref() {
                Ok(line) => line.as_str(),
                Err(msg) => *msg,
            };
            SetWindowTextW(view.edit, wide(text).as_ptr());
            send(view.edit, EM_SETSEL, 0, 0);
            send(view.edit, EM_SCROLLCARET, 0, 0);
            Self::edit_scrollbar(view.edit);
        }
    }

    pub(super) fn image_info(&self) -> Option<&ImageInfo> {
        match &self.panel.as_ref()?.page {
            panel::Page::Image(i) => Some(i),
            _ => None,
        }
    }
    pub(super) unsafe fn show_image_info(&mut self) {
        if self.stale() || !self.live_table() {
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
        let info = ImageInfo {
            key: key.clone(),
            name: row.name.clone(),
            result: None,
            command: None,
            security: false,
        };
        if self.show_panel(panel::Page::Image(Box::new(info))) {
            self.schedule();
            self.workers
                .request(Request::Image(Arc::downgrade(&key), false));
        }
    }
    pub(super) fn image_reply(
        &mut self,
        key: Arc<Key>,
        result: Result<Box<actions::image::Info>, &'static str>,
    ) {
        if let Some(panel::Page::Image(info)) = self.panel.as_mut().map(|p| &mut p.page) {
            if Arc::ptr_eq(&info.key, &key) {
                info.result = Some(result);
            }
        }
    }
    pub(super) unsafe fn image_action(&mut self, id: usize) {
        if id == COMMAND_LINE {
            return self.toggle_command();
        }
        if matches!(id, PERF_REFRESH | FILE_DETAILS | FILE_SECURITY) {
            self.hide_command();
        }
        let Some(info) = self.image_info() else {
            return;
        };
        if matches!(id, PERF_REFRESH | FILE_DETAILS | FILE_SECURITY) {
            let security = match id {
                FILE_SECURITY => true,
                FILE_DETAILS => false,
                _ => info.security,
            };
            let cached = matches!(&info.result, Some(Ok(d)) if !security || d.security.is_some());
            let reload = id == PERF_REFRESH || (security != info.security && !cached);
            if let Some(panel::Page::Image(info)) = self.panel.as_mut().map(|p| &mut p.page) {
                info.security = security;
                if reload {
                    // Supersede both queued and in-flight work, even for the same PID.
                    info.key = Arc::new(*info.key);
                    info.result = None;
                    self.workers
                        .request(Request::Image(Arc::downgrade(&info.key), security));
                }
            }
            self.notice = None;
        } else if id == COPY_HASH {
            if info.tab() == FILE_SECURITY {
                if let Some(digest) = info.digest().map(str::to_owned) {
                    self.copy(&digest, "SHA-256 copied.");
                }
            }
        } else if let Some(Ok(details)) = &info.result {
            let path = details.path.clone();
            let key = *info.key;
            if id == COPY {
                self.copy(&path, "Path copied.");
            } else if id == LOCATION && !self.busy {
                self.busy = true;
                self.workers.request(Request::Reveal(key));
            }
        }
        InvalidateRect(self.h, null(), 0);
    }
    pub(super) fn image_tab_rect(&self, index: i32) -> RECT {
        let start = self.px(18);
        let width = (self.page_width() - self.px(162)).min(self.px(600));
        RECT {
            left: start + width * index / 3,
            right: start + width * (index + 1) / 3,
            top: self.px(56),
            bottom: self.px(96),
        }
    }
    pub(super) fn hash_rect(&self) -> RECT {
        RECT {
            left: self.page_width() - self.px(171),
            right: self.page_width() - self.px(24),
            top: self.height - self.px(136),
            bottom: self.height - self.px(96),
        }
    }
    pub(super) fn image_hit(&self, pt: POINT) -> Option<usize> {
        let info = self.image_info()?;
        let p = |v| self.px(v);
        let w = self.page_width();
        let inside =
            |r: RECT| (r.left..r.right).contains(&pt.x) && (r.top..r.bottom).contains(&pt.y);
        for (i, id) in [FILE_DETAILS, FILE_SECURITY, COMMAND_LINE]
            .into_iter()
            .enumerate()
        {
            if inside(self.image_tab_rect(i as i32)) {
                return (info.tab() != id).then_some(id);
            }
        }
        if info.tab() == FILE_SECURITY && info.digest().is_some() && inside(self.hash_rect()) {
            return Some(COPY_HASH);
        }
        if (p(55)..p(97)).contains(&pt.y) && (w - p(136)..w - p(18)).contains(&pt.x) {
            return Some(PERF_REFRESH);
        } else if info.command.is_none()
            && matches!(info.result, Some(Ok(_)))
            && (p(107)..p(169)).contains(&pt.y)
        {
            if (w - p(138)..w - p(18)).contains(&pt.x) {
                return Some(LOCATION);
            } else if (w - p(248)..w - p(138)).contains(&pt.x) {
                return Some(COPY);
            }
        }
        None
    }
    pub(super) unsafe fn image_click(&mut self, pt: POINT) {
        if let Some(id) = self.image_hit(pt) {
            self.image_action(id);
        }
    }
}
