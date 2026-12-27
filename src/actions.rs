use crate::{
    collect::{open, times, Handle},
    model::Key,
};
use std::ptr::{null, null_mut};
use windows_sys::Win32::{
    Foundation::*,
    System::{Com::*, Threading::*},
    UI::{
        Shell::{SHOpenFolderAndSelectItems, SHParseDisplayName},
        WindowsAndMessaging::*,
    },
};

pub mod command;
pub mod image;
pub mod launch;
pub mod scheduling;
pub mod suspension;
pub mod threads;
pub mod tree;

pub use crate::timing::started;
type Result<T> = std::result::Result<T, &'static str>;
pub(crate) fn verified(key: Key, rights: u32) -> Result<Handle> {
    if key.born == 0 {
        return Err("Process identity unavailable.");
    }
    let h = open(key.pid, rights).ok_or("Access denied or process exited.")?;
    if times(&h).map(|t| t.0) != Some(key.born) {
        return Err("Process changed or exited.");
    }
    Ok(h)
}
pub fn path(key: Key) -> Result<String> {
    let h = verified(key, 0)?;
    // Most paths fit on the stack. Keep the full Windows limit for long paths.
    let mut short = [0u16; 512];
    let mut long;
    let mut buf = &mut short[..];
    let mut n = buf.len() as u32;
    if unsafe { QueryFullProcessImageNameW(h.0, 0, buf.as_mut_ptr(), &mut n) } == 0 {
        if unsafe { GetLastError() } != ERROR_INSUFFICIENT_BUFFER {
            return Err("Path unavailable.");
        }
        long = vec![0u16; 32768];
        buf = &mut long;
        n = buf.len() as u32;
        if unsafe { QueryFullProcessImageNameW(h.0, 0, buf.as_mut_ptr(), &mut n) } == 0 {
            return Err("Path unavailable.");
        }
    }
    String::from_utf16(&buf[..n as usize]).map_err(|_| "Path unavailable.")
}

// Launch only the fixed Windows Settings URI, never text from a process.
pub fn startup_apps() -> Result<&'static str> {
    use windows_sys::{core::w, Win32::UI::Shell::ShellExecuteW};
    unsafe {
        if CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32) < 0 {
            return Err("Windows Settings is unavailable.");
        }
        let status = ShellExecuteW(
            null_mut(),
            w!("open"),
            w!("ms-settings:startupapps"),
            null(),
            null(),
            SW_SHOWNORMAL,
        );
        CoUninitialize();
        if status as isize > 32 {
            Ok("Opened Startup apps in Windows Settings.")
        } else {
            Err("Could not open Startup apps. Open Settings → Apps → Startup.")
        }
    }
}

pub fn reveal(key: Key) -> Result<&'static str> {
    reveal_file(&path(key)?)
}

pub fn reveal_file(path: &str) -> Result<&'static str> {
    let full: Vec<u16> = path.encode_utf16().chain(Some(0)).collect();
    unsafe {
        if CoInitializeEx(null(), COINIT_APARTMENTTHREADED as u32) < 0 {
            return Err("File Explorer is unavailable.");
        }
        let mut item = null_mut();
        let parsed = SHParseDisplayName(full.as_ptr(), null_mut(), &mut item, 0, null_mut());
        let result = if parsed < 0 || item.is_null() {
            Err("File location unavailable.")
        } else if SHOpenFolderAndSelectItems(item, 0, null(), 0) < 0 {
            Err("Could not open the file location.")
        } else {
            Ok("File location opened.")
        };
        CoTaskMemFree(item.cast());
        CoUninitialize();
        result
    }
}
fn target(key: Key, rights: u32) -> Result<Handle> {
    if key.pid <= 4 || key.pid == std::process::id() {
        return Err("Protected target.");
    }
    let h = verified(key, rights | PROCESS_SYNCHRONIZE)?;
    let mut critical = 0;
    unsafe {
        if IsProcessCritical(h.0, &mut critical) == 0 || critical != 0 {
            return Err("Critical or unverified process.");
        }
        if WaitForSingleObject(h.0, 0) != WAIT_TIMEOUT {
            return Err("Process already exited.");
        }
    }
    Ok(h)
}
pub fn end(key: Key) -> Result<&'static str> {
    let h = target(key, PROCESS_TERMINATE)?;
    unsafe {
        if TerminateProcess(h.0, 1) == 0 {
            return Err("Windows denied termination.");
        }
        match WaitForSingleObject(h.0, 2000) {
            WAIT_OBJECT_0 => Ok("Process ended."),
            WAIT_TIMEOUT => Ok("Termination still pending."),
            _ => Err("Cannot verify termination."),
        }
    }
}
pub fn close(window: crate::desktops::Target, title: &str) -> Result<&'static str> {
    let h = target(window.owner, 0)?;
    unsafe {
        if !window.can_close(title) || WaitForSingleObject(h.0, 0) != WAIT_TIMEOUT {
            return Err("Window changed, closed or stopped responding. No request sent.");
        }
        if SendMessageTimeoutW(
            window.handle as HWND,
            WM_CLOSE,
            0,
            0,
            SMTO_ABORTIFHUNG | SMTO_BLOCK,
            1500,
            null_mut(),
        ) == 0
        {
            return Err("Close request timed out or failed.");
        }
    }
    Ok("Close requested. The application may ask you to save.")
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn identity_mismatch_and_self_blocked() {
        let pid = std::process::id();
        let born = times(&open(pid, 0).unwrap()).unwrap().0;
        assert!(path(Key { pid, born }).is_ok());
        assert!(path(Key {
            pid,
            born: born + 1
        })
        .is_err());
        assert!(target(Key { pid, born }, 0).is_err());
        assert!(reveal(Key {
            pid,
            born: born + 1
        })
        .is_err());
    }
    #[test]
    fn disposable_child_only() {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "actions::tests::sleeper"])
            .spawn()
            .unwrap();
        let pid = child.id();
        let h = open(pid, 0).unwrap();
        let born = times(&h).unwrap().0;
        assert!(end(Key {
            pid,
            born: born + 1
        })
        .is_err());
        assert!(child.try_wait().unwrap().is_none());
        let result = end(Key { pid, born });
        if result.is_err() {
            let _ = child.kill();
        }
        child.wait().unwrap();
        assert!(result.is_ok());
    }
    #[test]
    #[ignore]
    fn sleeper() {
        std::thread::sleep(std::time::Duration::from_secs(10));
    }
}
