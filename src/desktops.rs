//! On-demand top-level window discovery. No hook or per-process polling.
use crate::{collect, model::Key};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM},
    Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED},
    UI::WindowsAndMessaging::*,
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Target {
    pub handle: usize,
    pub thread: u32,
    pub owner: Key,
}

pub struct Window {
    pub target: Target,
    pub title: String,
    pub minimized: bool,
    pub hung: bool,
}

unsafe fn eligible(h: HWND) -> bool {
    if IsWindowVisible(h) == 0 || h == GetShellWindow() {
        return false;
    }
    let style = GetWindowLongW(h, GWL_EXSTYLE) as u32;
    if style & WS_EX_NOACTIVATE != 0
        || (style & WS_EX_TOOLWINDOW != 0 && style & WS_EX_APPWINDOW == 0)
    {
        return false;
    }
    let mut cloaked = 0u32;
    DwmGetWindowAttribute(
        h,
        DWMWA_CLOAKED as u32,
        (&mut cloaked as *mut u32).cast(),
        4,
    );
    if cloaked != 0 {
        return false;
    }
    let mut class = [0u16; 32];
    let len = GetClassNameW(h, class.as_mut_ptr(), class.len() as i32);
    len > 0
        && !class[..len as usize]
            .iter()
            .copied()
            .eq("Ghost".encode_utf16())
}
unsafe fn owner_matches(h: HWND, thread: u32, pid: u32) -> bool {
    let mut current = 0;
    GetWindowThreadProcessId(h, &mut current) == thread && current == pid
}

unsafe fn title(h: HWND) -> Option<String> {
    let mut buf = [0u16; 1024];
    let n = GetWindowTextW(h, buf.as_mut_ptr(), buf.len() as i32);
    if n <= 0 {
        return None;
    }
    let value = String::from_utf16_lossy(&buf[..n as usize]);
    (!value.trim().is_empty()).then_some(value)
}

unsafe extern "system" fn visit(h: HWND, param: LPARAM) -> i32 {
    let mut pid = 0;
    let thread = GetWindowThreadProcessId(h, &mut pid);
    // Never call GetWindowText on our own thread's windows from this worker.
    if thread == 0 || pid == 0 || pid == std::process::id() || !eligible(h) {
        return 1;
    }
    let Some(title) = title(h) else {
        return 1;
    };
    let born = collect::open(pid, 0)
        .and_then(|p| collect::times(&p))
        .map_or(0, |t| t.0);
    if owner_matches(h, thread, pid) {
        let rows = &mut *(param as *mut Vec<Window>);
        rows.push(Window {
            target: Target {
                handle: h as usize,
                thread,
                owner: Key { pid, born },
            },
            title,
            minimized: IsIconic(h) != 0,
            hung: IsHungAppWindow(h) != 0,
        });
    }
    1
}

pub fn enumerate() -> Option<Vec<Window>> {
    let mut rows = Vec::new();
    let ok = unsafe { EnumWindows(Some(visit), std::ptr::from_mut(&mut rows) as LPARAM) };
    (ok != 0).then_some(rows)
}

impl Target {
    pub fn valid(self) -> bool {
        let h = self.handle as HWND;
        self.owner.born != 0
            && collect::open(self.owner.pid, 0)
                .and_then(|p| collect::times(&p))
                .is_some_and(|(born, _)| born == self.owner.born)
            && unsafe { eligible(h) && owner_matches(h, self.thread, self.owner.pid) }
    }

    pub fn can_close(self, expected: &str) -> bool {
        let h = self.handle as HWND;
        // Never authorize a close against a truncated title or a different document.
        self.owner.pid > 4
            && self.owner.pid != std::process::id()
            && expected.encode_utf16().count() < 1023
            && self.valid()
            && unsafe {
                IsHungAppWindow(h) == 0
                    && title(h).as_deref() == Some(expected)
                    && owner_matches(h, self.thread, self.owner.pid)
            }
    }
    pub fn activate(self) -> Result<(), &'static str> {
        if !self.valid() {
            return Err("Window changed or closed. Refresh and select it again.");
        }
        let h = self.handle as HWND;
        unsafe {
            if IsHungAppWindow(h) != 0 {
                return Err("Window is not responding. Use Show in tree to inspect its process.");
            }
            if IsIconic(h) != 0 && ShowWindowAsync(h, SW_RESTORE) == 0 {
                return Err("Windows could not restore this window.");
            }
            if !owner_matches(h, self.thread, self.owner.pid) || SetForegroundWindow(h) == 0 {
                return Err("Windows could not switch focus. Check the taskbar.");
            }
        }
        Ok(())
    }
}
