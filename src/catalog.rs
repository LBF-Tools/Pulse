//! On-demand inventories. Only the worker touches the SCM, registry or file system.
use crate::model::Key;
use std::{
    mem::size_of,
    os::windows::ffi::OsStringExt,
    path::PathBuf,
    ptr::{null, null_mut},
};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Storage::FileSystem::GetDriveTypeW,
        System::{Com::CoTaskMemFree, Registry::*, Services::*},
        UI::Shell::{
            FOLDERID_CommonStartup, FOLDERID_Startup, SHGetKnownFolderPath, KF_FLAG_DONT_VERIFY,
        },
    },
};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Kind {
    Services,
    Startup,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Source {
    Service(u32),
    Run,
    Run32,
    Folder,
}
#[derive(Debug, Eq, PartialEq)]
pub struct Entry {
    pub name: String,
    pub detail: String,
    pub source: Source,
    pub user: bool,
    pub pid: u32,
}
impl Entry {
    pub fn label(&self) -> &'static str {
        match self.source {
            Source::Service(state) => match state {
                SERVICE_RUNNING => "Running",
                SERVICE_STOPPED => "Stopped",
                SERVICE_PAUSED => "Paused",
                SERVICE_START_PENDING => "Starting",
                SERVICE_STOP_PENDING => "Stopping",
                SERVICE_PAUSE_PENDING => "Pausing",
                SERVICE_CONTINUE_PENDING => "Resuming",
                _ => "Unknown",
            },
            Source::Run => "Registry",
            Source::Run32 => "Registry · 32-bit",
            Source::Folder => "Startup folder",
        }
    }
    pub fn scope(&self) -> &'static str {
        if self.user {
            "My account"
        } else {
            "All users"
        }
    }
    pub fn tab(&self) -> usize {
        match self.source {
            Source::Service(SERVICE_RUNNING) => 1,
            Source::Service(SERVICE_STOPPED) => 2,
            Source::Service(_) => 3,
            _ if self.user => 1,
            _ => 2,
        }
    }
    pub fn same(&self, other: &Entry) -> bool {
        match (self.source, other.source) {
            (Source::Service(_), Source::Service(_)) => self.detail == other.detail,
            _ => self.source == other.source && self.user == other.user && self.name == other.name,
        }
    }
    pub fn copy_text(&self) -> String {
        let field = if matches!(self.source, Source::Service(_)) {
            if self.pid > 0 {
                self.pid.to_string()
            } else {
                String::new()
            }
        } else {
            self.scope().to_owned()
        };
        format!(
            "{}\t{}\t{}\t{}",
            self.name,
            self.label(),
            field,
            self.detail
        )
    }
}
#[derive(Default, Debug, Eq, PartialEq)]
pub struct Inventory {
    pub rows: Vec<Entry>,
    pub issue: Option<&'static str>,
}

pub fn read(kind: Kind) -> Inventory {
    let mut list = Inventory::default();
    match kind {
        Kind::Services => {
            if services(&mut list.rows).is_err() {
                list.issue = Some(if list.rows.is_empty() {
                    "Windows could not enumerate services."
                } else {
                    "Only some services could be read."
                });
            }
        }
        Kind::Startup => {
            let mut partial = false;
            for (root, user, view) in [
                (HKEY_CURRENT_USER, true, KEY_WOW64_64KEY),
                (HKEY_LOCAL_MACHINE, false, KEY_WOW64_64KEY),
                (HKEY_LOCAL_MACHINE, false, KEY_WOW64_32KEY),
            ] {
                partial |= run_entries(root, user, view, &mut list.rows).is_err();
            }
            for user in [true, false] {
                partial |= startup_folder(user, &mut list.rows).is_err();
            }
            if partial {
                list.issue = Some("Some startup locations or entries could not be read.");
            }
        }
    }
    list.rows.sort_by_cached_key(|r| r.name.to_lowercase());
    list
}

struct Sc(SC_HANDLE);
impl Drop for Sc {
    fn drop(&mut self) {
        unsafe {
            CloseServiceHandle(self.0);
        }
    }
}
fn manager(access: u32) -> Result<Sc, ()> {
    let h = unsafe { OpenSCManagerW(null(), null(), access) };
    if h.is_null() {
        Err(())
    } else {
        Ok(Sc(h))
    }
}
fn host_pid(status: &SERVICE_STATUS_PROCESS) -> u32 {
    match status.dwCurrentState {
        SERVICE_RUNNING | SERVICE_PAUSED | SERVICE_CONTINUE_PENDING | SERVICE_PAUSE_PENDING => {
            status.dwProcessId
        }
        _ => 0,
    }
}
// Service strings point into the same allocation as the returned records.
// Validate the start and terminator before decoding, including the last page.
fn sc_string(buf: &[u16], s: *const u16) -> Result<String, ()> {
    let off = (s as usize).checked_sub(buf.as_ptr() as usize).ok_or(())?;
    if off % 2 != 0 {
        return Err(());
    }
    let tail = buf.get(off / 2..).ok_or(())?;
    let end = tail.iter().position(|&x| x == 0).ok_or(())?;
    Ok(String::from_utf16_lossy(&tail[..end]))
}
fn services(rows: &mut Vec<Entry>) -> Result<(), ()> {
    let scm = manager(SC_MANAGER_ENUMERATE_SERVICE)?;
    let mut page = vec![0u64; 256 * 1024 / 8];
    let mut resume = 0;
    for _ in 0..64 {
        let prior = resume;
        let (mut need, mut count) = (0, 0);
        let capacity = size_of_val(page.as_slice());
        let ok = unsafe {
            EnumServicesStatusExW(
                scm.0,
                SC_ENUM_PROCESS_INFO,
                SERVICE_WIN32,
                SERVICE_STATE_ALL,
                page.as_mut_ptr().cast(),
                capacity as u32,
                &mut need,
                &mut count,
                &mut resume,
                null(),
            )
        };
        if ok == 0 && unsafe { GetLastError() } != ERROR_MORE_DATA {
            return Err(());
        }
        if count as usize > capacity / size_of::<ENUM_SERVICE_STATUS_PROCESSW>() {
            return Err(());
        }
        // All bytes are initialized. The allocation is aligned for x64 SCM records.
        let text = unsafe { std::slice::from_raw_parts(page.as_ptr().cast::<u16>(), capacity / 2) };
        for i in 0..count as usize {
            let record = unsafe {
                page.as_ptr()
                    .cast::<ENUM_SERVICE_STATUS_PROCESSW>()
                    .add(i)
                    .read()
            };
            let status = record.ServiceStatusProcess;
            rows.push(Entry {
                name: sc_string(text, record.lpDisplayName)?,
                detail: sc_string(text, record.lpServiceName)?,
                source: Source::Service(status.dwCurrentState),
                user: false,
                pid: host_pid(&status),
            });
        }
        if ok != 0 {
            return Ok(());
        }
        if prior == resume || count == 0 {
            return Err(());
        }
    }
    Err(())
}

// Recheck only the requested service on navigation. No per-service handles
// are opened by the periodic enumeration.
pub fn verify_host(name: &str, key: Key) -> Result<(), &'static str> {
    let scm = manager(SC_MANAGER_CONNECT).map_err(|_| "Service manager unavailable.")?;
    let name: Vec<u16> = name.encode_utf16().chain(Some(0)).collect();
    let service = unsafe { OpenServiceW(scm.0, name.as_ptr(), SERVICE_QUERY_STATUS) };
    if service.is_null() {
        return Err("Service unavailable or access denied.");
    }
    let service = Sc(service);
    let mut status = SERVICE_STATUS_PROCESS::default();
    let mut need = 0;
    let ok = unsafe {
        QueryServiceStatusEx(
            service.0,
            SC_STATUS_PROCESS_INFO,
            (&mut status as *mut SERVICE_STATUS_PROCESS).cast(),
            size_of::<SERVICE_STATUS_PROCESS>() as u32,
            &mut need,
        )
    };
    if ok == 0 || key.pid == 0 || host_pid(&status) != key.pid {
        return Err("The service host changed or exited. Refresh and retry.");
    }
    Ok(())
}

struct Reg(HKEY);
impl Drop for Reg {
    fn drop(&mut self) {
        unsafe {
            RegCloseKey(self.0);
        }
    }
}
fn run_entries(root: HKEY, user: bool, view: u32, rows: &mut Vec<Entry>) -> Result<(), ()> {
    let mut raw = null_mut();
    let path = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
    match unsafe { RegOpenKeyExW(root, path, 0, KEY_QUERY_VALUE | view, &mut raw) } {
        ERROR_FILE_NOT_FOUND => return Ok(()),
        ERROR_SUCCESS => {}
        _ => return Err(()),
    }
    let key = Reg(raw);
    let mut name = vec![0u16; 16384];
    let mut value = vec![0u16; 32768];
    let mut partial = false;
    for i in 0..4096 {
        let (mut chars, mut bytes, mut ty) = (name.len() as u32, (value.len() * 2) as u32, 0);
        match unsafe {
            RegEnumValueW(
                key.0,
                i,
                name.as_mut_ptr(),
                &mut chars,
                null(),
                &mut ty,
                value.as_mut_ptr().cast(),
                &mut bytes,
            )
        } {
            ERROR_NO_MORE_ITEMS => return if partial { Err(()) } else { Ok(()) },
            ERROR_MORE_DATA => {
                partial = true;
                continue;
            }
            ERROR_SUCCESS => {}
            _ => return Err(()),
        }
        if !matches!(ty, REG_SZ | REG_EXPAND_SZ) || bytes % 2 != 0 {
            partial = true;
            continue;
        }
        let units = &value[..bytes as usize / 2];
        let n = units.iter().position(|&c| c == 0).unwrap_or(units.len());
        if n == 0 {
            continue;
        }
        let label = if chars == 0 {
            "(Default)".into()
        } else {
            String::from_utf16_lossy(&name[..chars as usize])
        };
        rows.push(Entry {
            name: label,
            detail: String::from_utf16_lossy(&units[..n]),
            source: if view == KEY_WOW64_32KEY {
                Source::Run32
            } else {
                Source::Run
            },
            user,
            pid: 0,
        });
    }
    Err(())
}
fn startup_folder(user: bool, rows: &mut Vec<Entry>) -> Result<(), ()> {
    let id = if user {
        FOLDERID_Startup
    } else {
        FOLDERID_CommonStartup
    };
    let mut path = null_mut();
    let hr =
        unsafe { SHGetKnownFolderPath(&id, KF_FLAG_DONT_VERIFY as u32, null_mut(), &mut path) };
    let folder = if hr >= 0 && !path.is_null() {
        // SHGetKnownFolderPath returns a null-terminated CoTaskMem string.
        unsafe {
            let mut len = 0;
            while *path.add(len) != 0 {
                len += 1;
            }
            Some(PathBuf::from(std::ffi::OsString::from_wide(
                std::slice::from_raw_parts(path, len),
            )))
        }
    } else {
        None
    };
    unsafe {
        CoTaskMemFree(path.cast());
    }
    let folder = folder.ok_or(())?;
    // Skip UNC and mapped-drive folders. Do not start a network lookup
    // when the user opens a local inventory.
    let drive = match folder.components().next() {
        Some(std::path::Component::Prefix(prefix)) => match prefix.kind() {
            std::path::Prefix::Disk(letter) | std::path::Prefix::VerbatimDisk(letter) => {
                [letter as u16, 58, 92, 0]
            }
            _ => return Err(()),
        },
        _ => return Err(()),
    };
    if unsafe { GetDriveTypeW(drive.as_ptr()) } != 3 {
        return Err(());
    }
    let entries = match std::fs::read_dir(folder) {
        Ok(e) => e,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(_) => return Err(()),
    };
    for file in entries {
        let file = file.map_err(|_| ())?;
        let name = file.file_name().to_string_lossy().into_owned();
        if name.eq_ignore_ascii_case("desktop.ini") || file.file_type().map_err(|_| ())?.is_dir() {
            continue;
        }
        rows.push(Entry {
            name,
            detail: file.path().to_string_lossy().into_owned(),
            source: Source::Folder,
            user,
            pid: 0,
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalid_pointers_and_unterminated_names_are_rejected() {
        let buf = [65, 0, 66];
        assert_eq!(sc_string(&buf, buf.as_ptr()).unwrap(), "A");
        assert!(sc_string(&buf, null()).is_err());
        assert!(sc_string(&buf, buf[2..].as_ptr()).is_err());
        assert!(sc_string(&buf, buf.as_ptr().wrapping_add(4)).is_err());
    }
    #[test]
    fn never_use_pending_or_stopped_pids() {
        for state in [
            SERVICE_STOP_PENDING,
            SERVICE_START_PENDING,
            SERVICE_STOPPED,
            SERVICE_RUNNING,
            SERVICE_PAUSED,
        ] {
            let s = SERVICE_STATUS_PROCESS {
                dwProcessId: 81,
                dwCurrentState: state,
                ..Default::default()
            };
            assert_eq!(
                host_pid(&s),
                if matches!(state, SERVICE_RUNNING | SERVICE_PAUSED) {
                    81
                } else {
                    0
                }
            );
        }
    }
    #[test]
    fn live_service_snapshot_contains_running_services() {
        let data = read(Kind::Services);
        assert!(data.issue.is_none());
        assert!(data.rows.iter().any(|r| r.pid != 0 && r.tab() == 1));
        assert!(data
            .rows
            .iter()
            .all(|r| !r.detail.is_empty() && (r.tab() != 2 || r.pid == 0)));
    }
}
