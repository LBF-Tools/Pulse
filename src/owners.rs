//! One read-only Restart Manager session per requested file.
use crate::{collect::filetime, model::Key};
use std::{os::windows::ffi::OsStrExt, path::Path, ptr::null};
use windows_sys::Win32::{
    Foundation::*,
    Storage::FileSystem::{GetFileAttributesW, FILE_ATTRIBUTE_DIRECTORY, INVALID_FILE_ATTRIBUTES},
    System::RestartManager::*,
};

#[derive(Debug)]
pub struct Owner {
    pub key: Key,
    pub name: String,
    pub service: String,
}
#[derive(Debug)]
pub struct Report {
    pub owners: Vec<Owner>,
    pub incomplete: bool,
}

pub type Outcome = Result<Report, String>;
struct Session(u32);
impl Drop for Session {
    fn drop(&mut self) {
        unsafe {
            RmEndSession(self.0);
        }
    }
}

fn label(s: &[u16]) -> String {
    String::from_utf16_lossy(&s[..s.iter().position(|&x| x == 0).unwrap_or(s.len())])
        .trim()
        .to_owned()
}
fn error(code: u32) -> String {
    format!("Windows could not check this file (error {code}).")
}

fn report(rows: &[RM_PROCESS_INFO], reasons: u32) -> Report {
    let mut owners: Vec<_> = rows
        .iter()
        .map(|r| Owner {
            key: Key {
                pid: r.Process.dwProcessId,
                born: filetime(r.Process.ProcessStartTime),
            },
            name: {
                // Some executables advertise a single space as the file description.
                let name = label(&r.strAppName);
                if !name.is_empty() {
                    name
                } else if r.ApplicationType == RmConsole {
                    "Console application".into()
                } else if r.ApplicationType == RmService {
                    "Windows service".into()
                } else if r.ApplicationType == RmExplorer {
                    "File Explorer".into()
                } else {
                    "Application".into()
                }
            },
            service: label(&r.strServiceShortName),
        })
        .collect();
    owners.sort_unstable_by(|a, b| a.key.cmp(&b.key).then(a.service.cmp(&b.service)));
    owners.dedup_by(|a, b| a.key == b.key && a.service == b.service && a.key.born != 0);
    Report {
        owners,
        incomplete: reasons != 0,
    }
}

pub fn find(path: &Path) -> Outcome {
    let mut path: Vec<_> = path.as_os_str().encode_wide().collect();
    if path.is_empty() || path.contains(&0) {
        return Err("Select one file to check.".into());
    }
    path.push(0);
    // All filesystem access, including validation, takes place on the worker.
    unsafe {
        let attrs = GetFileAttributesW(path.as_ptr());
        if attrs == INVALID_FILE_ATTRIBUTES {
            match GetLastError() {
                ERROR_SHARING_VIOLATION => {}
                ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND => {
                    return Err("File not found. It may have been moved or deleted.".into())
                }
                ERROR_ACCESS_DENIED => {
                    return Err("Access denied. Windows could not check this file.".into())
                }
                code => return Err(error(code)),
            }
        } else if attrs & FILE_ATTRIBUTE_DIRECTORY != 0 {
            return Err("Choose a single file. Folders are not supported.".into());
        }
        let mut id = 0;
        let mut key = [0u16; CCH_RM_SESSION_KEY as usize + 1];
        let status = RmStartSession(&mut id, 0, key.as_mut_ptr());
        if status != ERROR_SUCCESS {
            return Err(error(status));
        }
        let session = Session(id);
        let status = RmRegisterResources(session.0, 1, &path.as_ptr(), 0, null(), 0, null());
        if status != ERROR_SUCCESS {
            return Err(error(status));
        }
        // Most files have zero or one user. Retry if the list grows mid-query.
        let mut rows = vec![RM_PROCESS_INFO::default(); 4];
        for _ in 0..5 {
            let mut count = rows.len() as u32;
            let mut needed = 0;
            let mut reasons = 0;
            match RmGetList(
                session.0,
                &mut needed,
                &mut count,
                rows.as_mut_ptr(),
                &mut reasons,
            ) {
                ERROR_SUCCESS if count as usize <= rows.len() => {
                    return Ok(report(&rows[..count as usize], reasons))
                }
                ERROR_MORE_DATA if needed <= 4096 => {
                    rows.resize(needed as usize, RM_PROCESS_INFO::default());
                }
                ERROR_MORE_DATA => return Err("Too many results to display safely.".into()),
                code => return Err(error(code)),
            }
        }
        Err("The file users changed during the scan. Press F5 to retry.".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn whitespace_only_descriptions_get_a_visible_label() {
        let mut r = RM_PROCESS_INFO {
            ApplicationType: RmConsole,
            ..Default::default()
        };
        r.strAppName[0] = 32;
        assert_eq!(report(&[r], 0).owners[0].name, "Console application");
    }
    #[test]
    fn report_retains_creation_time_and_service_identity() {
        let mut row = RM_PROCESS_INFO::default();
        row.Process.dwProcessId = 17;
        row.Process.ProcessStartTime.dwLowDateTime = 123;
        row.strAppName[0] = 65;
        let mut other = row;
        other.Process.ProcessStartTime.dwHighDateTime = 1;
        let mut service = row;
        service.strServiceShortName[0] = 66;
        let r = report(&[row, row, other, service], 1);
        assert!(r.incomplete);
        assert_eq!(r.owners.len(), 3);
        assert_eq!(r.owners[0].name, "A");
        assert_eq!(r.owners[1].service, "B");
        assert_eq!(r.owners[2].key.born, (1 << 32) + 123);
    }
    #[test]
    fn missing_files_and_folders_are_not_empty_successes() {
        let dir = std::env::temp_dir();
        assert!(find(&dir).is_err());
        assert!(find(&dir.join(format!("pulse-missing-{}.no-file", std::process::id()))).is_err());
    }
    #[test]
    fn exclusive_handle_is_identified_and_disappears_after_release() {
        use std::{fs::OpenOptions, os::windows::fs::OpenOptionsExt};
        let path = std::env::temp_dir().join(format!("Pulse check Ω-{}.tmp", std::process::id()));
        let f = OpenOptions::new()
            .create_new(true)
            .write(true)
            .share_mode(0)
            .open(&path)
            .unwrap();
        let held = find(&path);
        drop(f);
        let released = find(&path);
        std::fs::remove_file(&path).unwrap();
        let pid = std::process::id();
        let expected = Key {
            pid,
            born: crate::collect::times(&crate::collect::open(pid, 0).unwrap())
                .unwrap()
                .0,
        };
        assert!(held.unwrap().owners.iter().any(|o| o.key == expected));
        assert!(!released.unwrap().owners.iter().any(|o| o.key == expected));
    }
}
