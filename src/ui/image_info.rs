use super::*;
use std::sync::Arc;
pub(super) struct ImageInfo {
    pub key: Arc<Key>,
    pub name: String,
    pub command: Option<CommandView>,
    pub result: Option<Result<Box<actions::image::Info>, &'static str>>,
}
pub(super) struct CommandView {
    token: Arc<Key>,
    pub edit: HWND,
}
impl App {
    pub(super) fn command_edit(&self) -> Option<HWND> {
        Some(self.image_info()?.command.as_ref()?.edit)
    }
    unsafe fn command_scrollbar(&self, edit: HWND) {
        let mut r = RECT::default();
        send(edit, EM_GETRECT, 0, ptr(&mut r));
        let lines = send(edit, EM_GETLINECOUNT, 0, 0) as i32;
        let mut font = TEXTMETRICW::default();
        let dc = GetDC(edit);
        if !dc.is_null() {
            let previous = SelectObject(dc, self.fonts[0]);
            let measured = GetTextMetricsW(dc, &mut font) != 0;
            SelectObject(dc, previous);
            ReleaseDC(edit, dc);
            if measured {
                ShowScrollBar(
                    edit,
                    SB_VERT,
                    i32::from(lines * font.tmHeight > r.bottom - r.top),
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
            self.command_scrollbar(edit);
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
            self.command_scrollbar(view.edit);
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
        };
        if self.show_panel(panel::Page::Image(Box::new(info))) {
            self.schedule();
            self.workers.request(Request::Image(Arc::downgrade(&key)));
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
        if id == PERF_REFRESH {
            self.hide_command();
        }
        let Some(info) = self.image_info() else {
            return;
        };
        if id == PERF_REFRESH {
            let key = Arc::new(*info.key);
            if let Some(panel::Page::Image(info)) = self.panel.as_mut().map(|p| &mut p.page) {
                info.key = key.clone();
                info.result = None;
            }
            self.notice = None;
            self.workers.request(Request::Image(Arc::downgrade(&key)));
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
    pub(super) unsafe fn image_click(&mut self, pt: POINT) {
        let p = |v| self.px(v);
        let w = self.width;
        if (p(55)..p(97)).contains(&pt.y) && (w - p(136)..w - p(18)).contains(&pt.x) {
            self.image_action(PERF_REFRESH);
        } else if (p(55)..p(97)).contains(&pt.y) && (w - p(329)..w - p(136)).contains(&pt.x) {
            self.image_action(COMMAND_LINE);
        } else if self.command_edit().is_none() && (p(107)..p(169)).contains(&pt.y) {
            if (w - p(138)..w - p(18)).contains(&pt.x) {
                self.image_action(LOCATION);
            } else if (w - p(248)..w - p(138)).contains(&pt.x) {
                self.image_action(COPY);
            }
        }
    }
}
