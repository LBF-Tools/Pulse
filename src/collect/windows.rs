//! Only used by Apps and is:hung. Never send messages to another app's thread.
use super::{open, times, Row};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM},
    UI::WindowsAndMessaging::*,
};

pub fn flag_unresponsive(mut rows: &mut [Row]) {
    // EnumWindows calls back synchronously, on this worker thread.
    unsafe {
        EnumWindows(Some(visit), std::ptr::from_mut(&mut rows) as LPARAM);
    }
}

unsafe extern "system" fn visit(window: HWND, context: LPARAM) -> i32 {
    if IsWindowVisible(window) == 0 || IsHungAppWindow(window) == 0 {
        return 1;
    }
    // Windows considers every ghost window hung. Do not mark the host
    // of a replacement window as the offending application.
    let mut class = [0u16; 32];
    let len = GetClassNameW(window, class.as_mut_ptr(), class.len() as i32);
    if len == 0
        || class[..len as usize]
            .iter()
            .copied()
            .eq("Ghost".encode_utf16())
    {
        return 1;
    }
    let mut pid = 0;
    let thread = GetWindowThreadProcessId(window, &mut pid);
    let rows = &mut *(context as *mut &mut [Row]);
    let Some(row) = rows.iter_mut().find(|r| r.key.pid == pid) else {
        return 1;
    };
    if thread != 0 && !row.hung && row.key.born != 0 {
        if let Some(process) = open(pid, 0) {
            let mut owner = 0;
            row.hung = times(&process).is_some_and(|(born, _)| born == row.key.born)
                && GetWindowThreadProcessId(window, &mut owner) == thread
                && owner == pid;
        }
    }
    1
}
