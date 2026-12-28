//! Windows logon sessions. A session is not an ownership boundary.
use crate::model::Row;
use std::{collections::BTreeMap, ptr::null_mut};
use windows_sys::Win32::System::RemoteDesktop::*;

// A process started in a locked or disconnected session won't receive
// the original notification. Read just these flags once, off the UI thread.
pub fn initial_holds() -> Option<(bool, bool)> {
    let mut buffer = null_mut();
    let mut bytes = 0;
    unsafe {
        if WTSQuerySessionInformationW(
            WTS_CURRENT_SERVER_HANDLE,
            WTS_CURRENT_SESSION,
            WTSSessionInfoEx,
            &mut buffer,
            &mut bytes,
        ) == 0
            || buffer.is_null()
        {
            return None;
        }
        let flags = if bytes as usize >= size_of::<WTSINFOEXW>() {
            let info = &*buffer.cast::<WTSINFOEXW>();
            (info.Level == 1).then(|| {
                let state = &info.Data.WTSInfoExLevel1;
                (
                    state.SessionFlags as u32 == WTS_SESSIONSTATE_LOCK,
                    state.SessionState == WTSDisconnected,
                )
            })
        } else {
            None
        };
        WTSFreeMemory(buffer.cast());
        flags
    }
}

pub struct Session {
    pub id: u32,
    pub user: String,
    pub state: &'static str,
}

fn account(id: u32, field: WTS_INFO_CLASS) -> String {
    let mut value = null_mut();
    let mut bytes = 0;
    unsafe {
        if WTSQuerySessionInformationW(WTS_CURRENT_SERVER_HANDLE, id, field, &mut value, &mut bytes)
            == 0
            || value.is_null()
        {
            return String::new();
        }
        let buf = std::slice::from_raw_parts(value, (bytes as usize / 2).min(1024));
        let end = buf.iter().position(|&x| x == 0).unwrap_or(buf.len());
        let text = String::from_utf16_lossy(&buf[..end]).replace(['\r', '\n', '\t'], " ");
        WTSFreeMemory(value.cast());
        text
    }
}

pub fn enumerate() -> Option<Vec<Session>> {
    let mut sessions = null_mut();
    let mut count = 0;
    unsafe {
        if WTSEnumerateSessionsW(WTS_CURRENT_SERVER_HANDLE, 0, 1, &mut sessions, &mut count) == 0
            || sessions.is_null()
        {
            return None;
        }
        let mut found = Vec::new();
        for entry in std::slice::from_raw_parts(sessions, count as usize) {
            let id = entry.SessionId;
            if id == 0 || entry.State == WTSListen || id == u32::MAX {
                continue;
            }
            let name = account(id, WTSUserName);
            let domain = if name.is_empty() {
                String::new()
            } else {
                account(id, WTSDomainName)
            };
            let user = if domain.is_empty() {
                name
            } else {
                format!("{domain}\\{name}")
            };
            let state = if entry.State == WTSActive {
                "Active"
            } else if entry.State == WTSDisconnected {
                "Disconnected"
            } else if entry.State == WTSConnected {
                "Connected"
            } else if entry.State == WTSIdle {
                "Idle"
            } else {
                "Other"
            };
            found.push(Session { id, user, state });
        }
        WTSFreeMemory(sessions.cast());
        Some(found)
    }
}

#[derive(Default)]
pub struct Usage {
    pub id: u32,
    pub count: usize,
    pub cpu: f64,
    pub measured: usize,
    pub top_cpu: Option<usize>,
    pub top_memory: Option<usize>,
    pub memory: Option<u64>,
}

pub fn summarize(rows: &[Row], sessions: &[Session]) -> (Vec<Usage>, usize) {
    let mut groups = BTreeMap::new();
    let mut unknown = 0;
    for s in sessions {
        if !s.user.is_empty() {
            groups.insert(
                s.id,
                Usage {
                    id: s.id,
                    memory: Some(0),
                    ..Default::default()
                },
            );
        }
    }
    for (index, row) in rows.iter().enumerate() {
        let Some(details) = row.details else {
            unknown += 1;
            continue;
        };
        let id = details.session;
        let u = groups.entry(id).or_insert_with(|| Usage {
            id,
            memory: Some(0),
            ..Default::default()
        });
        u.count += 1;
        if let Some(cpu) = row.cpu {
            u.cpu += cpu;
            u.measured += 1;
            if cpu > 0. && u.top_cpu.is_none_or(|i| rows[i].cpu < row.cpu) {
                u.top_cpu = Some(index);
            }
        }
        if row.memory.is_some() && u.top_memory.is_none_or(|i| rows[i].memory < row.memory) {
            u.top_memory = Some(index);
        }
        u.memory = u.memory.zip(row.memory).and_then(|(a, b)| a.checked_add(b));
    }
    // Interactive sessions first, service processes last.
    let mut items: Vec<_> = groups.into_values().collect();
    if items.first().is_some_and(|s| s.id == 0) {
        items.rotate_left(1);
    }
    (items, unknown)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Details;
    #[test]
    fn totals_preserve_session_identity_and_missing_measurements() {
        let row = |session, cpu, memory| Row {
            details: Some(Details {
                session,
                handles: 0,
                private_bytes: 0,
            }),
            cpu,
            memory,
            ..Default::default()
        };
        let (items, unknown) = summarize(
            &[
                row(0, Some(3.), Some(8)),
                row(7, None, Some(2)),
                row(7, Some(5.), Some(4)),
                row(8, Some(2.), None),
                Row::default(),
            ],
            &[
                Session {
                    id: 9,
                    user: "same".into(),
                    state: "Disconnected",
                },
                Session {
                    id: 7,
                    user: "same".into(),
                    state: "Active",
                },
            ],
        );
        assert_eq!(items.iter().map(|u| u.id).collect::<Vec<_>>(), [7, 8, 9, 0]);
        assert_eq!(
            (
                items[0].count,
                items[0].measured,
                items[0].memory,
                items[0].cpu
            ),
            (2, 1, Some(6), 5.)
        );
        assert_eq!(items[0].top_cpu, Some(2));
        assert_eq!(items[0].top_memory, Some(2));
        assert_eq!(items[1].top_memory, None);
        assert_eq!(items[2].top_cpu, None);
        assert_eq!(items[1].memory, None);
        assert_eq!(items[2].count, 0);
        assert_eq!(unknown, 1);
    }
}
