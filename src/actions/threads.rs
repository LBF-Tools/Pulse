//! Point-in-time, read-only thread inspection. Never request debug privileges.
use super::verified;
use crate::{
    collect::{filetime, Handle},
    model::Key,
};
use std::{
    mem::size_of,
    ptr::null_mut,
    sync::Weak,
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{
        Diagnostics::{Debug::*, ToolHelp::*},
        Threading::*,
    },
    UI::WindowsAndMessaging::*,
};

const LIMIT: usize = 256;
pub type Report = Result<Scan, &'static str>;
pub struct Scan {
    pub rows: Vec<Thread>,
    pub total: usize,
    pub at: String,
}
#[derive(Default)]
pub struct Thread {
    pub id: u32,
    pub born: u64,
    pub title: String,
    pub window: bool,
    pub hung: bool,
    pub priority: i32,
    pub cpu: Option<u64>,
    pub wait: Wait,
}
#[derive(Default)]
pub struct Wait {
    pub cycle: bool,
    pub blocked: bool,
    pub partial: bool,
    pub steps: Vec<String>,
}
impl Wait {
    pub fn status(&self) -> &'static str {
        if self.cycle {
            "Wait cycle"
        } else if self.steps.is_empty() {
            "Unavailable"
        } else if self.blocked {
            "Waiting"
        } else if self.partial {
            "Incomplete"
        } else {
            "No wait found"
        }
    }
}
struct Session(*mut std::ffi::c_void);
impl Drop for Session {
    fn drop(&mut self) {
        if !self.0.is_null() {
            unsafe { CloseThreadWaitChainSession(self.0) }
        }
    }
}

#[allow(non_upper_case_globals)]
fn decode(nodes: &[WAITCHAIN_NODE_INFO], cycle: bool, pid: u32, tid: u32) -> Wait {
    let Some(root) = nodes.first().filter(|n| n.ObjectType == WctThreadType) else {
        return Wait::default();
    };
    // Only read ThreadObject for nodes tagged WctThreadType.
    let first = unsafe { root.Anonymous.ThreadObject };
    if first.ProcessId != pid || first.ThreadId != tid {
        return Wait::default();
    }
    let mut wait = Wait {
        cycle,
        blocked: root.ObjectStatus == WctStatusBlocked || nodes.len() > 1,
        ..Default::default()
    };
    for n in nodes {
        wait.partial |= matches!(
            n.ObjectStatus,
            WctStatusNoAccess
                | WctStatusError
                | WctStatusUnknown
                | WctStatusPidOnly
                | WctStatusPidOnlyRpcss
        );
        let step = match n.ObjectType {
            WctThreadType => {
                let t = unsafe { n.Anonymous.ThreadObject };
                if t.ThreadId == 0 {
                    format!("PID {}", t.ProcessId)
                } else if t.ProcessId == pid {
                    format!("Thread {}", t.ThreadId)
                } else {
                    format!("PID {} / TID {}", t.ProcessId, t.ThreadId)
                }
            }
            WctCriticalSectionType => "Critical section".into(),
            WctMutexType => "Mutex".into(),
            WctThreadWaitType => "Thread wait".into(),
            WctProcessWaitType => "Process wait".into(),
            WctSendMessageType => "Window message".into(),
            WctAlpcType => "Local IPC".into(),
            WctComType | WctComActivationType => "COM call".into(),
            WctSocketIoType => "Socket I/O".into(),
            WctSmbIoType => "File share I/O".into(),
            _ => {
                wait.partial = true;
                "Unknown resource".into()
            }
        };
        wait.steps.push(step);
    }
    wait
}
impl Session {
    fn wait(&self, pid: u32, tid: u32) -> Wait {
        let mut nodes = [WAITCHAIN_NODE_INFO::default(); WCT_MAX_NODE_COUNT as usize];
        let mut count = WCT_MAX_NODE_COUNT;
        let mut cycle = 0;
        if self.0.is_null()
            || unsafe {
                GetThreadWaitChain(
                    self.0,
                    0,
                    WCT_OUT_OF_PROC_FLAG,
                    tid,
                    &mut count,
                    nodes.as_mut_ptr(),
                    &mut cycle,
                )
            } == 0
            || count > WCT_MAX_NODE_COUNT
        {
            return Wait::default();
        }
        decode(&nodes[..count as usize], cycle != 0, pid, tid)
    }
}
struct Windows {
    pid: u32,
    owners: Vec<(u32, bool)>,
}
unsafe extern "system" fn visit(hwnd: HWND, data: LPARAM) -> i32 {
    let w = &mut *(data as *mut Windows);
    let mut pid = 0;
    let tid = GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == w.pid && tid != 0 && IsWindowVisible(hwnd) != 0 {
        w.owners.push((tid, IsHungAppWindow(hwnd) != 0));
    }
    1
}
unsafe fn name(handle: HANDLE) -> String {
    let mut ptr = null_mut();
    if GetThreadDescription(handle, &mut ptr) < 0 || ptr.is_null() {
        return String::new();
    }
    let mut len = 0;
    while len < 128 && *ptr.add(len) != 0 {
        len += 1;
    }
    let s = String::from_utf16_lossy(std::slice::from_raw_parts(ptr, len));
    LocalFree(ptr.cast());
    s
}
fn inspect(pid: u32, row: &mut Thread, session: &Session) -> bool {
    unsafe {
        let raw = OpenThread(THREAD_QUERY_LIMITED_INFORMATION, 0, row.id);
        if raw.is_null() {
            return false;
        }
        let h = Handle(raw);
        if GetProcessIdOfThread(h.0) != pid {
            return false;
        }
        let [mut born, mut exited, mut kernel, mut user] = [FILETIME::default(); 4];
        if GetThreadTimes(h.0, &mut born, &mut exited, &mut kernel, &mut user) == 0 {
            return false;
        }
        row.born = filetime(born);
        row.cpu = Some(filetime(kernel).saturating_add(filetime(user)));
        row.title = name(h.0);
        if row.id != GetCurrentThreadId() {
            row.wait = session.wait(pid, row.id);
        }
        // Keep the handle open across the wait query and reject exited threads.
        let mut code = 0;
        GetExitCodeThread(h.0, &mut code) != 0 && code == STILL_ACTIVE as u32
    }
}
pub fn read(target: &Weak<Key>) -> Report {
    let key = *target.upgrade().ok_or("Inspection canceled.")?;
    let process = verified(key, 0)?;
    let mut windows = Windows {
        pid: key.pid,
        owners: vec![],
    };
    let mut rows = Vec::new();
    unsafe {
        EnumWindows(Some(visit), std::ptr::from_mut(&mut windows) as LPARAM);
        let raw = CreateToolhelp32Snapshot(TH32CS_SNAPTHREAD, 0);
        if raw == INVALID_HANDLE_VALUE {
            return Err("Windows could not list threads. Press F5 to retry.");
        }
        let snapshot = Handle(raw);
        let mut entry = THREADENTRY32 {
            dwSize: size_of::<THREADENTRY32>() as u32,
            ..Default::default()
        };
        let mut more = Thread32First(snapshot.0, &mut entry);
        while more != 0 {
            if entry.th32OwnerProcessID == key.pid {
                let id = entry.th32ThreadID;
                let window = windows.owners.iter().any(|&(tid, _)| tid == id);
                let hung = windows.owners.contains(&(id, true));
                rows.push(Thread {
                    id,
                    window,
                    hung,
                    priority: entry.tpBasePri,
                    ..Default::default()
                });
            }
            entry.dwSize = size_of::<THREADENTRY32>() as u32;
            more = Thread32Next(snapshot.0, &mut entry);
        }
        if GetLastError() != ERROR_NO_MORE_FILES {
            return Err("Thread list interrupted. Press F5 to retry.");
        }
    }
    let total = rows.len();
    rows.sort_unstable_by_key(|r| (!r.hung, !r.window, r.id));
    rows.truncate(LIMIT);
    let session = Session(unsafe { OpenThreadWaitChainSession(0, None) });
    let started = Instant::now();
    rows.retain_mut(|r| {
        target.strong_count() > 0
            && started.elapsed() < Duration::from_secs(3)
            && inspect(key.pid, r, &session)
    });
    let mut exit = 0;
    if unsafe { GetExitCodeProcess(process.0, &mut exit) } == 0 || exit != STILL_ACTIVE as u32 {
        return Err("Process exited. Return to the live list.");
    }
    if rows.is_empty() {
        return Err("No accessible threads. The process may have exited or access was denied.");
    }
    rows.sort_unstable_by_key(|r| {
        (
            !r.wait.cycle,
            !r.hung,
            r.wait.steps.len() <= 1,
            !r.wait.blocked,
            !r.window,
            std::cmp::Reverse(r.cpu),
            r.id,
        )
    });
    let mut t = SYSTEMTIME::default();
    unsafe {
        windows_sys::Win32::System::SystemInformation::GetLocalTime(&mut t);
    }
    Ok(Scan {
        rows,
        total,
        at: format!("{:02}:{:02}:{:02}", t.wHour, t.wMinute, t.wSecond),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    fn thread(pid: u32, tid: u32) -> WAITCHAIN_NODE_INFO {
        let mut n = WAITCHAIN_NODE_INFO {
            ObjectType: WctThreadType,
            ObjectStatus: WctStatusBlocked,
            ..Default::default()
        };
        n.Anonymous.ThreadObject = WAITCHAIN_NODE_INFO_0_1 {
            ProcessId: pid,
            ThreadId: tid,
            ..Default::default()
        };
        n
    }
    #[test]
    fn chains_require_matching_root_and_keep_external_owners() {
        let mutex = WAITCHAIN_NODE_INFO {
            ObjectType: WctMutexType,
            ObjectStatus: WctStatusOwned,
            ..Default::default()
        };
        let mut owner = thread(17, 89);
        owner.ObjectStatus = WctStatusNoAccess;
        let chain = [thread(33, 50), mutex, owner];
        let wait = decode(&chain, true, 33, 50);
        assert!(wait.blocked && wait.partial && wait.cycle);
        assert_eq!(wait.steps, ["Thread 50", "Mutex", "PID 17 / TID 89"]);
        assert!(decode(&chain, false, 33, 51).steps.is_empty());
        assert!(decode(&chain, false, 34, 50).steps.is_empty());
        assert!(decode(&[], false, 33, 50).steps.is_empty());
        assert!(decode(&chain[1..], false, 33, 50).steps.is_empty());
    }
    #[test]
    fn reads_current_process_and_rejects_reused_pid() {
        let pid = std::process::id();
        let born = crate::collect::times(&crate::collect::open(pid, 0).unwrap())
            .unwrap()
            .0;
        let id = Arc::new(Key { pid, born });
        let scan = read(&Arc::downgrade(&id)).unwrap();
        assert!(scan.rows.iter().all(|r| r.born != 0 && r.cpu.is_some()));
        let mut current = Thread {
            id: unsafe { GetCurrentThreadId() },
            ..Default::default()
        };
        assert!(inspect(pid, &mut current, &Session(null_mut())));
        assert!(current.born >= born);
        assert!(scan.total >= scan.rows.len());
        let bad = Arc::new(Key {
            pid,
            born: born + 1,
        });
        assert!(read(&Arc::downgrade(&bad)).is_err());
    }
}
