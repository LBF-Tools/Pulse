//! A Windows 11 process state change owns exactly one suspension.
//! Closing the last handle undoes it, even on abnormal termination of Pulse.
use super::*;
use windows_sys::{
    core::w,
    Win32::{Security::*, System::LibraryLoader::*},
};

pub struct Suspension {
    pub key: Key,
    _state: Handle,
    process: Handle,
}
// Both handles are owned kernel objects, with no thread-local affinity.
// Move them from the worker into the window's list of active suspensions.
unsafe impl Send for Suspension {}
impl Suspension {
    pub fn live(&self) -> bool {
        unsafe { WaitForSingleObject(self.process.0, 0) == WAIT_TIMEOUT }
    }
}

pub(super) fn logon(process: HANDLE) -> Result<LUID> {
    let mut raw = null_mut();
    let err = "Could not verify the process logon.";
    if unsafe { OpenProcessToken(process, TOKEN_QUERY, &mut raw) } == 0 {
        return Err(err);
    }
    let token = Handle(raw);
    let mut info = TOKEN_STATISTICS::default();
    let mut len = 0;
    if unsafe {
        GetTokenInformation(
            token.0,
            TokenStatistics,
            std::ptr::from_mut(&mut info).cast(),
            std::mem::size_of_val(&info) as u32,
            &mut len,
        )
    } == 0
    {
        return Err(err);
    }
    Ok(info.AuthenticationId)
}

pub fn suspend(key: Key) -> Result<Suspension> {
    let process = target(key, PROCESS_SUSPEND_RESUME | PROCESS_SET_INFORMATION)?;
    let own = logon(unsafe { GetCurrentProcess() })?;
    let other = logon(process.0)?;
    if (own.LowPart, own.HighPart) != (other.LowPart, other.HighPart) {
        return Err("Only apps in your sign-in session can be suspended.");
    }

    // Resolve the native APIs at use time. Never fall back to unbalanced
    // per-thread suspension on systems without state-change objects.
    type Create =
        unsafe extern "system" fn(*mut HANDLE, u32, *const std::ffi::c_void, HANDLE, u32) -> i32;
    type Change =
        unsafe extern "system" fn(HANDLE, HANDLE, u32, *mut std::ffi::c_void, usize, u32) -> i32;
    let missing = "Recoverable suspension is unavailable on this version of Windows.";
    unsafe {
        let dll = GetModuleHandleW(w!("ntdll.dll"));
        if dll.is_null() {
            return Err(missing);
        }
        let create =
            GetProcAddress(dll, c"NtCreateProcessStateChange".as_ptr().cast()).ok_or(missing)?;
        let change = GetProcAddress(dll, c"NtChangeProcessState".as_ptr().cast()).ok_or(missing)?;
        let create: Create = std::mem::transmute(create);
        let change: Change = std::mem::transmute(change);
        let mut raw = null_mut();
        if create(&mut raw, 1, null(), process.0, 0) < 0 || raw.is_null() {
            return Err("Windows denied creation of a suspension handle.");
        }
        let state = Handle(raw);
        if change(state.0, process.0, 0, null_mut(), 0, 0) < 0 {
            return Err("Windows denied suspension.");
        }
        Ok(Suspension {
            key,
            _state: state,
            process,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scoped_suspension() {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "actions::tests::sleeper"])
            .spawn()
            .unwrap();
        let pid = child.id();
        let born = times(&open(pid, 0).unwrap()).unwrap().0;
        assert!(suspend(Key {
            pid,
            born: born + 1
        })
        .is_err());
        let guard = suspend(Key { pid, born }).unwrap();
        assert_eq!(guard.key.pid, pid);
        assert!(guard.live());
        drop(guard);
        child.kill().unwrap();
        child.wait().unwrap();
    }
}
