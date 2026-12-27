use super::panel::Page;
use super::*;
use crate::owners::{Outcome, Owner};
use std::{ffi::OsString, os::windows::ffi::OsStringExt, path::PathBuf, sync::Arc};
use windows_sys::Win32::UI::{
    Controls::Dialogs::*,
    Shell::{DragFinish, DragQueryFileW, HDROP},
};

pub(super) struct Lookup {
    pub path: Arc<PathBuf>,
    pub result: Option<Outcome>,
    pub checked: Option<Instant>,
    pub selected: usize,
}
impl Lookup {
    pub fn entries(&self) -> &[Owner] {
        self.result
            .as_ref()
            .and_then(|r| r.as_ref().ok())
            .map_or(&[], |r| r.owners.as_slice())
    }
    pub fn start(&self, page: usize) -> usize {
        self.selected / page * page
    }
}
pub(super) enum Hit {
    Pick,
    Refresh,
    Row(usize),
    Prev,
    Next,
}

#[test]
fn picker_requires_an_active_app() {
    // A queued menu command must be harmless if the parent has already closed.
    assert!(APP.with(|s| s.borrow().is_none()));
    unsafe {
        pick(null_mut());
    }
}

unsafe fn dropped_path(drop: HDROP) -> Option<PathBuf> {
    if DragQueryFileW(drop, u32::MAX, null_mut(), 0) != 1 {
        return None;
    }
    let n = DragQueryFileW(drop, 0, null_mut(), 0);
    if !(1..=32767).contains(&n) {
        return None;
    }
    let mut buf = vec![0u16; (n + 1) as usize];
    (DragQueryFileW(drop, 0, buf.as_mut_ptr(), n + 1) == n)
        .then(|| PathBuf::from(OsString::from_wide(&buf[..n as usize])))
}

#[test]
fn shell_drop_requires_a_single_unicode_path() {
    use windows_sys::Win32::{System::Memory::*, UI::Shell::DROPFILES};
    unsafe fn parse(paths: &str) -> Option<PathBuf> {
        let names = wide(paths);
        let header = DROPFILES {
            pFiles: size_of::<DROPFILES>() as u32,
            fWide: 1,
            ..Default::default()
        };
        let data = GlobalAlloc(GMEM_MOVEABLE, size_of::<DROPFILES>() + names.len() * 2);
        assert!(!data.is_null());
        let addr = GlobalLock(data).cast::<DROPFILES>();
        assert!(!addr.is_null());
        addr.write_unaligned(header);
        std::ptr::copy_nonoverlapping(names.as_ptr(), addr.add(1).cast(), names.len());
        GlobalUnlock(data);
        let path = dropped_path(data);
        DragFinish(data);
        path
    }
    unsafe {
        assert_eq!(
            parse("C:\\Local data\\Ω.txt\0"),
            Some(PathBuf::from("C:\\Local data\\Ω.txt"))
        );
        assert!(parse("C:\\a.txt\0C:\\b.txt\0").is_none());
    }
}

// The native picker runs its own message loop. Don't hold an APP borrow across it.
pub(super) unsafe fn pick(h: HWND) {
    if !APP.with(|s| {
        s.try_borrow()
            .is_ok_and(|s| s.as_ref().is_some_and(App::can_pick_file))
    }) {
        return;
    }
    let mut buffer = vec![0u16; 32768];
    let mut dialog = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: h,
        lpstrTitle: w!("Find file users"),
        lpstrFilter: w!("All files\0*.*\0"),
        lpstrFile: buffer.as_mut_ptr(),
        nMaxFile: buffer.len() as u32,
        Flags: OFN_EXPLORER
            | OFN_NOCHANGEDIR
            | OFN_SHAREAWARE
            | OFN_FILEMUSTEXIST
            | OFN_PATHMUSTEXIST
            | OFN_DONTADDTORECENT
            | OFN_HIDEREADONLY
            | OFN_NOTESTFILECREATE
            | OFN_NODEREFERENCELINKS,
        ..Default::default()
    };
    if GetOpenFileNameW(&mut dialog) != 0 {
        if let Some(len) = buffer.iter().position(|&n| n == 0) {
            let path = PathBuf::from(OsString::from_wide(&buffer[..len]));
            APP.with(|s| {
                if let Some(app) = s.borrow_mut().as_mut() {
                    app.open_file(path);
                }
            });
        }
    } else if CommDlgExtendedError() != 0 {
        MessageBoxW(
            h,
            w!("Windows could not open the file picker. Try dragging the file onto Pulse."),
            w!("Pulse"),
            MB_ICONWARNING,
        );
    }
}

impl App {
    pub(super) fn file_lookup(&self) -> Option<&Lookup> {
        match &self.panel.as_ref()?.page {
            Page::File(f) => Some(f),
            _ => None,
        }
    }
    fn lookup_mut(&mut self) -> Option<&mut Lookup> {
        match &mut self.panel.as_mut()?.page {
            Page::File(f) => Some(f),
            _ => None,
        }
    }
    pub(super) fn can_pick_file(&self) -> bool {
        !self.busy
            && !self.paused
            && self.watch.is_none()
            && self.review.is_none()
            && (self.panel.is_none() || self.file_lookup().is_some())
    }
    pub(super) unsafe fn drop_file(&mut self, drop: HDROP) {
        let path = if self.can_pick_file() {
            dropped_path(drop)
        } else {
            None
        };
        DragFinish(drop);
        if let Some(path) = path {
            self.open_file(path);
        } else if self.panel.is_none() && self.can_pick_file() {
            self.note("Drop one file at a time.");
            InvalidateRect(self.h, null(), 0);
        }
    }
    pub(super) unsafe fn open_file(&mut self, path: PathBuf) {
        if !self.can_pick_file() {
            return;
        }
        let path = Arc::new(std::path::absolute(&path).unwrap_or(path));
        let next = Lookup {
            path: path.clone(),
            result: None,
            checked: None,
            selected: 0,
        };
        if let Some(current) = self.lookup_mut() {
            *current = next;
        } else if !self.show_panel(Page::File(Box::new(next))) {
            return;
        }
        self.workers.request(Request::Owners(Arc::downgrade(&path)));
        InvalidateRect(self.h, null(), 0);
    }
    pub(super) unsafe fn refresh_file(&mut self) {
        if let Some(f) = self.file_lookup().filter(|f| f.result.is_some()) {
            self.open_file((*f.path).clone());
        }
    }
    pub(super) fn file_reply(&mut self, id: Arc<PathBuf>, result: Outcome) {
        // A new Arc identifies each request, including repeated checks of the same path.
        if let Some(f) = self.lookup_mut().filter(|f| Arc::ptr_eq(&f.path, &id)) {
            f.result = Some(result);
            f.checked = Some(Instant::now());
        }
    }
    pub(super) fn file_page_size(&self) -> usize {
        ((self.height - self.px(294)) / self.px(53)).max(1) as usize
    }
    pub(super) fn file_hit(&self, point: POINT) -> Option<Hit> {
        let f = self.file_lookup()?;
        let p = |v| self.px(v);
        let x = point.x;
        let y = point.y;
        if (p(55)..p(99)).contains(&y) {
            if (self.width - p(158)..self.width - p(18)).contains(&x) {
                return Some(Hit::Pick);
            }
            if f.result.is_some() && (self.width - p(298)..self.width - p(164)).contains(&x) {
                return Some(Hit::Refresh);
            }
        }
        let page = self.file_page_size();
        let start = f.start(page);
        if (self.height - p(87)..self.height - p(44)).contains(&y) {
            if start > 0 && (self.width - p(206)..self.width - p(107)).contains(&x) {
                return Some(Hit::Prev);
            }
            if start + page < f.entries().len()
                && (self.width - p(106)..self.width - p(18)).contains(&x)
            {
                return Some(Hit::Next);
            }
        }
        if (p(18)..self.width - p(18)).contains(&x) && y >= p(205) {
            let pos = ((y - p(205)) / p(53)) as usize;
            if pos < page && self.is_live_key(f.entries().get(start + pos)?.key) {
                return Some(Hit::Row(start + pos));
            }
        }
        None
    }
    pub(super) unsafe fn file_action(&mut self, hit: Hit) {
        match hit {
            Hit::Pick => {
                PostMessageW(self.h, WM_COMMAND, FILE_PICK, 0);
            }
            Hit::Refresh => self.refresh_file(),
            Hit::Prev => {
                self.file_key(VK_PRIOR);
            }
            Hit::Next => {
                self.file_key(VK_NEXT);
            }
            Hit::Row(index) => {
                if let Some(entry) = self.file_lookup().and_then(|f| f.entries().get(index)) {
                    self.show_live_key(entry.key);
                }
            }
        }
    }
    pub(super) unsafe fn file_key(&mut self, key: u16) -> bool {
        let page = self.file_page_size();
        let Some(f) = self.lookup_mut() else {
            return false;
        };
        let last = f.entries().len().saturating_sub(1);
        match key {
            VK_ESCAPE => self.close_panel(),
            VK_F5 => self.refresh_file(),
            VK_RETURN if !f.entries().is_empty() => {
                let key = f.entries()[f.selected].key;
                self.show_live_key(key);
            }
            VK_DOWN | VK_NEXT => {
                f.selected = (f.selected + if key == VK_DOWN { 1 } else { page }).min(last)
            }
            VK_UP | VK_PRIOR => {
                f.selected = f
                    .selected
                    .saturating_sub(if key == VK_UP { 1 } else { page })
            }
            VK_HOME => f.selected = 0,
            VK_END => f.selected = last,
            _ => return false,
        }
        InvalidateRect(self.h, null(), 0);
        true
    }
}
