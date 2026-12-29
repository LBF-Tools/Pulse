use crate::model::{Deltas, Details, Key, Row, Snapshot};
#[cfg(test)]
mod benchmark;
use std::{
    mem::size_of,
    time::{Duration, Instant},
};
use windows_sys::{
    Wdk::System::SystemInformation::{NtQuerySystemInformation, SystemProcessInformation},
    Win32::{
        Foundation::*,
        System::{Diagnostics::ToolHelp::*, ProcessStatus::*, SystemInformation::*, Threading::*},
    },
};

mod windows;
pub use windows::flag_unresponsive;

pub struct Handle(pub HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
pub fn filetime(t: FILETIME) -> u64 {
    ((t.dwHighDateTime as u64) << 32) | t.dwLowDateTime as u64
}
pub fn times(h: &Handle) -> Option<(u64, u64)> {
    let [mut c, mut e, mut k, mut u] = [FILETIME::default(); 4];
    (unsafe { GetProcessTimes(h.0, &mut c, &mut e, &mut k, &mut u) } != 0)
        .then(|| (filetime(c), filetime(k) + filetime(u)))
}
pub fn open(pid: u32, extra: u32) -> Option<Handle> {
    let raw = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | extra, 0, pid) };
    (!raw.is_null()).then(|| Handle(raw))
}
#[derive(Clone, Copy)]
pub struct SystemSample {
    pub cores: u32,
    pub cpu: Option<(u64, u64)>,
    pub ram: Option<(u64, u64)>,
}
impl SystemSample {
    pub fn read() -> Self {
        let cores = unsafe { GetActiveProcessorCount(ALL_PROCESSOR_GROUPS) };
        Self {
            cores,
            cpu: system(cores),
            ram: ram(),
        }
    }
}
fn system(cores: u32) -> Option<(u64, u64)> {
    let [mut i, mut k, mut u] = [FILETIME::default(); 3];
    (cores <= 64 && unsafe { GetSystemTimes(&mut i, &mut k, &mut u) } != 0)
        .then(|| (filetime(i), filetime(k) + filetime(u)))
}
fn ram() -> Option<(u64, u64)> {
    let mut m = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    (unsafe { GlobalMemoryStatusEx(&mut m) } != 0).then_some((m.ullAvailPhys, m.ullTotalPhys))
}

// SYSTEM_PROCESS_INFORMATION on 64-bit Windows. The SDK reserves some timing
// fields. Reject incompatible layouts and verify our own creation time before
// trusting a batch. Never dereference pointers supplied inside a record.
#[cfg(test)]
fn parse(data: &[u8], expected: Key, rows: Vec<Row>) -> Option<Vec<Row>> {
    parse_records(data, expected, rows, false)
}

fn process_record(rest: &[u8]) -> Option<(&[u8], usize)> {
    let next = u32::from_le_bytes(rest.get(..4)?.try_into().ok()?) as usize;
    if !next.is_multiple_of(8) {
        return None;
    }
    let record = if next == 0 { rest } else { rest.get(..next)? };
    (record.len() >= 256).then_some((record, next))
}

fn parse_records(data: &[u8], expected: Key, mut rows: Vec<Row>, io: bool) -> Option<Vec<Row>> {
    // Count headers only when creating a buffer. Each live buffer is recycled,
    // so steady-state collection still takes one pass. A little headroom
    // avoids a reallocation as soon as another process starts.
    if rows.capacity() == 0 {
        let mut rest = data;
        let mut slots = 0;
        loop {
            let (_, next) = process_record(rest)?;
            slots += 1;
            if next == 0 {
                break;
            }
            rest = &rest[next..];
        }
        rows.try_reserve_exact(slots + 16).ok()?;
    }
    let mut pos = 0usize;
    let mut count = 0;
    let mut found = false;
    loop {
        let (r, next) = process_record(data.get(pos..)?)?;
        let u32at = |p: usize| u32::from_le_bytes(r[p..p + 4].try_into().unwrap());
        let u64at = |p: usize| u64::from_le_bytes(r[p..p + 8].try_into().unwrap());
        let pid = u32::try_from(u64at(80)).ok()?;
        if pid != 0 {
            let key = Key {
                pid,
                born: u64at(32),
            };
            found |= key == expected;
            let len = u16::from_le_bytes([r[56], r[57]]) as usize;
            if count == rows.len() {
                // Recycled snapshot buffers grow in blocks. A single extra
                // process should not double all retained row allocations.
                if count == rows.capacity() {
                    rows.try_reserve_exact(128).ok()?;
                }
                rows.push(Row::default());
            }
            let (row, remaining) = rows[count..].split_first_mut()?;
            count += 1;
            // Keep the allocation and folded search text only for the same
            // process instance and identical name. All counters are fresh.
            if len == 0 {
                row.name = if pid == 4 {
                    "System".into()
                } else {
                    format!("Process {pid}")
                };
                row.search = row.name.to_lowercase();
            } else {
                if !len.is_multiple_of(2) {
                    return None;
                }
                let start = (u64at(64) as usize).checked_sub(r.as_ptr() as usize)?;
                let bytes = r.get(start..start.checked_add(len)?)?;
                let units = bytes
                    .as_chunks::<2>()
                    .0
                    .iter()
                    .copied()
                    .map(u16::from_le_bytes);
                // An early exit shifts later rows in a recycled snapshot. Recover
                // just the text buffers, without moving counters. Limit the search
                // so even a fully reordered batch takes linear time.
                if row.key != key && key.born != 0 {
                    if let Some(old) = remaining.iter_mut().take(8).find(|r| r.key == key) {
                        std::mem::swap(&mut row.key, &mut old.key);
                        std::mem::swap(&mut row.name, &mut old.name);
                        std::mem::swap(&mut row.search, &mut old.search);
                    }
                }
                if row.key != key || key.born == 0 || !row.name.encode_utf16().eq(units.clone()) {
                    row.name.clear();
                    row.name.reserve(len / 2);
                    row.name.extend(
                        char::decode_utf16(units).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)),
                    );
                    row.search = row.name.to_lowercase();
                }
            }
            row.age = None;
            row.hung = false;
            row.pinned = false;
            row.key = key;
            row.parent = u32at(88);
            row.threads = u32at(4);
            row.memory = Some(u64at(144));
            // x64 SYSTEM_PROCESS_INFORMATION ends with an IO_COUNTERS layout.
            // The public SDK calls this Reserved7. Check it on our own process below.
            row.io = io.then(|| [u64at(232), u64at(240)]);
            row.ticks = u64at(40).checked_add(u64at(48));
            row.details = Some(Details {
                handles: u32at(96),
                session: u32at(100),
                private_bytes: u64at(200),
            });
            row.cpu = None;
            row.peak = None;
        }
        if next == 0 {
            break;
        }
        pos = pos.checked_add(next)?;
    }
    rows.truncate(count);
    if rows.capacity() > count + 512 {
        rows.shrink_to(count + 128);
    }
    found.then_some(rows)
}
// Sizes in aligned u64 words. The initial guess avoids a separate sizing
// query. Leave 128 KiB for process/thread churn after adapting to the host.
const INITIAL: usize = 2 * 1024 * 1024 / 8;
const LIMIT: usize = 64 * 1024 * 1024 / 8;
const SLACK: usize = 128 * 1024 / 8;

fn grow(buf: &mut Vec<u64>, words: usize) -> Option<()> {
    if words > LIMIT || words <= buf.len() {
        return None;
    }
    buf.try_reserve_exact(words - buf.len()).ok()?;
    buf.resize(words, 0);
    Some(())
}
fn query(buf: &mut Vec<u64>) -> Option<&[u8]> {
    for _ in 0..5 {
        let mut used = 0;
        let capacity = (buf.len() * 8) as u32;
        // SAFETY: aligned, initialized buffer, length in bytes and writable return length.
        let status = unsafe {
            NtQuerySystemInformation(
                SystemProcessInformation,
                buf.as_mut_ptr().cast(),
                capacity,
                &mut used,
            )
        };
        if status == STATUS_INFO_LENGTH_MISMATCH {
            let required = (used as usize).div_ceil(8);
            if required > LIMIT {
                return None;
            }
            let need = if required > buf.len() {
                required + SLACK
            } else {
                // A provider may report an incomplete size during churn.
                (buf.len() * 2).max(SLACK)
            };
            grow(buf, need.min(LIMIT))?;
            continue;
        }
        if status < 0 || used > capacity {
            return None;
        }
        return Some(unsafe { std::slice::from_raw_parts(buf.as_ptr().cast(), used as usize) });
    }
    None
}

#[derive(Default)]
struct Batch {
    words: Vec<u64>,
    small_scans: u8,
    io: bool,
    memory_verified: bool,
}
#[derive(Debug, PartialEq, Eq)]
enum Failure {
    Unavailable,
    InvalidLayout,
}

fn working_set(process: HANDLE) -> Option<u64> {
    let mut m = PROCESS_MEMORY_COUNTERS::default();
    let size = size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    (unsafe { K32GetProcessMemoryInfo(process, &mut m, size) } != 0)
        .then_some(m.WorkingSetSize as u64)
}

// Unlike cumulative counters, residency can move in either direction.
// Keep the same tolerance for the startup check and the desktop comparison.
fn working_set_miss(a: u64, value: u64, b: u64) -> u64 {
    let tolerance = (a.max(b) / 20).max(1024 * 1024);
    value
        .abs_diff(value.clamp(a.min(b), a.max(b)))
        .saturating_sub(tolerance)
}

fn verify_working_set(bounds: Option<(u64, u64)>, own: Option<u64>) -> Result<(), Failure> {
    match (bounds, own) {
        (Some((a, b)), Some(v)) if v > 0 && working_set_miss(a, v, b) == 0 => Ok(()),
        // A transient spike or failed reference read isn't evidence of a
        // permanent layout change. Use Win32 for now and retry later.
        _ => Err(Failure::Unavailable),
    }
}

impl Batch {
    fn read(&mut self, key: Key, spare: Vec<Row>) -> Result<Vec<Row>, Failure> {
        let first = self.words.is_empty();
        if first {
            grow(&mut self.words, INITIAL).ok_or(Failure::Unavailable)?;
        }
        // Check the x64 working set field once, bracketing the actual query
        // before parsing rows or shrinking the allocation changes residency.
        let reference = || working_set(unsafe { GetCurrentProcess() });
        let before = if self.memory_verified {
            None
        } else {
            reference()
        };
        checkpoint!("query_start");
        let data = query(&mut self.words).ok_or(Failure::Unavailable)?;
        checkpoint!("query_end");
        let bounds = before.and_then(|a| reference().map(|b| (a, b)));
        let used = data.len();
        let rows = parse_records(data, key, spare, self.io).ok_or(Failure::InvalidLayout)?;
        if !self.memory_verified {
            let own = rows.iter().find(|r| r.key == key).and_then(|r| r.memory);
            verify_working_set(bounds, own)?;
            self.memory_verified = true;
        }
        // Only resize after parsing. Embedded name offsets are relative
        // to the original allocation returned by Windows.
        self.trim(used, first);
        Ok(rows)
    }
    fn trim(&mut self, used: usize, first: bool) {
        let keep = used.div_ceil(8) + SLACK;
        if keep + SLACK > self.words.len() {
            self.small_scans = 0;
            return;
        }
        self.small_scans += 1;
        // Ignore short dips once the buffer is sized for this host.
        if first || self.small_scans >= 30 {
            self.words.truncate(keep);
            self.words.shrink_to_fit();
            self.small_scans = 0;
        }
    }
}
fn transfers(h: HANDLE) -> Option<[u64; 2]> {
    let mut counters = IO_COUNTERS::default();
    (unsafe { GetProcessIoCounters(h, &mut counters) } != 0)
        .then_some([counters.ReadTransferCount, counters.WriteTransferCount])
}

#[cfg(test)]
fn documented() -> Option<Vec<Row>> {
    documented_rows(false)
}
fn documented_rows(io: bool) -> Option<Vec<Row>> {
    unsafe {
        let mut before = FILETIME::default();
        GetSystemTimeAsFileTime(&mut before);
        let raw = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if raw == INVALID_HANDLE_VALUE {
            return None;
        }
        let snap = Handle(raw);
        let mut entry = PROCESSENTRY32W {
            dwSize: size_of::<PROCESSENTRY32W>() as u32,
            ..Default::default()
        };
        let mut ok = Process32FirstW(snap.0, &mut entry);
        let mut rows = Vec::new();
        while ok != 0 {
            let pid = entry.th32ProcessID;
            if pid != 0 {
                let n = entry
                    .szExeFile
                    .iter()
                    .position(|&c| c == 0)
                    .unwrap_or(entry.szExeFile.len());
                let name = String::from_utf16_lossy(&entry.szExeFile[..n]);
                let mut row = Row {
                    key: Key { pid, born: 0 },
                    parent: entry.th32ParentProcessID,
                    threads: entry.cntThreads,
                    search: name.to_lowercase(),
                    name,
                    ..Default::default()
                };
                if let Some(h) = open(pid, 0) {
                    if let Some((born, ticks)) = times(&h) {
                        // A PID could be reused between taking the snapshot and opening it.
                        if born <= filetime(before) {
                            row.key.born = born;
                            row.ticks = Some(ticks);
                            if io {
                                row.io = transfers(h.0);
                            }
                        }
                    }
                    if row.key.born != 0 {
                        row.memory = working_set(h.0);
                    }
                }
                rows.push(row);
            }
            ok = Process32NextW(snap.0, &mut entry);
        }
        (GetLastError() == ERROR_NO_MORE_FILES && !rows.is_empty()).then_some(rows)
    }
}
#[derive(Default)]
pub struct Collector {
    batch: Batch,
    deltas: Deltas,
    mode: Source,
    identity: Option<Key>,
    io: bool,
    io_verified: Option<bool>,
}
#[derive(Default)]
enum Source {
    #[default]
    Native,
    RetryAt(Instant),
    Compatibility,
}
impl Source {
    fn can_query(&self, now: Instant) -> bool {
        match self {
            Self::Native => true,
            Self::RetryAt(at) => now >= *at,
            Self::Compatibility => false,
        }
    }
    fn failed(reason: Failure, now: Instant) -> Self {
        match reason {
            Failure::Unavailable => Self::RetryAt(now + Duration::from_secs(30)),
            Failure::InvalidLayout => Self::Compatibility,
        }
    }
}
impl Collector {
    pub fn enable_io(&mut self, active: bool) {
        if self.io != active {
            self.io = active;
            self.deltas.clear_io();
        }
    }

    #[cfg(test)]
    fn sample(&mut self, spare: Vec<Row>) -> Option<Snapshot> {
        self.scan(spare, SystemSample::read())
    }
    // Destructive tree actions require a complete, validated batch.
    // The compatibility collector may lack creation times for some rows.
    pub fn verified_rows() -> Option<Vec<Row>> {
        Self::default().native(Vec::new()).ok()
    }
    fn native(&mut self, spare: Vec<Row>) -> Result<Vec<Row>, Failure> {
        let pid = std::process::id();
        if self.identity.is_none() {
            self.identity = open(pid, 0)
                .and_then(|h| times(&h))
                .map(|(born, _)| Key { pid, born });
        }
        let key = self.identity.ok_or(Failure::Unavailable)?;
        self.batch.io = self.io && self.io_verified != Some(false);
        let verify = self.batch.io && self.io_verified.is_none();
        let process = unsafe { GetCurrentProcess() };
        let before = if verify { transfers(process) } else { None };
        let mut rows = self.batch.read(key, spare)?;
        if verify {
            let own = rows.iter().find(|r| r.key == key).and_then(|r| r.io);
            let valid = before
                .zip(own)
                .zip(transfers(process))
                .is_some_and(|((a, v), b)| (0..2).all(|i| (a[i]..=b[i]).contains(&v[i])));
            self.io_verified = Some(valid);
            if !valid {
                for row in &mut rows {
                    row.io = None;
                }
            }
        }
        Ok(rows)
    }
    pub fn scan(&mut self, spare: Vec<Row>, system: SystemSample) -> Option<Snapshot> {
        let mut rows = if self.mode.can_query(Instant::now()) {
            match self.native(spare) {
                Ok(rows) => {
                    self.mode = Source::Native;
                    rows
                }
                Err(reason) => {
                    self.mode = Source::failed(reason, Instant::now());
                    self.batch = Batch::default();
                    documented_rows(self.io)?
                }
            }
        } else {
            documented_rows(self.io)?
        };
        checkpoint!("enumerated");
        let at = Instant::now();
        let cpu = self.deltas.update(&mut rows, at, system.cores, system.cpu);
        checkpoint!("deltas");
        Some(Snapshot {
            rows,
            cpu,
            ram: system.ram,
            at,
            fallback: !matches!(self.mode, Source::Native),
        })
    }
    pub fn reset(&mut self) {
        self.deltas = Deltas::default()
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn native_io_matches_windows_and_tracks_real_transfers() {
        let mut c = Collector::default();
        c.enable_io(true);
        let first = c.sample(Vec::new()).unwrap();
        assert_eq!(c.io_verified, Some(true));
        assert!(first.rows.iter().all(|row| row.io.is_none()));
        let path = std::env::temp_dir().join(format!("pulse-io-{}.tmp", std::process::id()));
        let mut f = std::fs::File::create_new(&path).unwrap();
        use std::io::Write;
        f.write_all(&[1; 65536]).unwrap();
        drop(f);
        let data = std::fs::read(&path);
        std::fs::remove_file(path).unwrap();
        assert_eq!(data.unwrap().len(), 65536);
        std::thread::sleep(Duration::from_millis(70));
        let next = c.sample(first.rows).unwrap();
        let own = next
            .rows
            .iter()
            .find(|r| r.key.pid == std::process::id())
            .unwrap();
        assert!(own.io.is_some_and(|[r, w]| r > 0 && w > 0));
        c.enable_io(false);
        let off = c.sample(next.rows).unwrap();
        assert!(off.rows.iter().all(|row| row.io.is_none()));
        c.enable_io(true);
        assert!(c
            .sample(off.rows)
            .unwrap()
            .rows
            .iter()
            .all(|row| row.io.is_none()));
    }

    #[test]
    fn residency_check_accepts_growth_and_shrinkage_with_bounded_drift() {
        const MIB: u64 = 1024 * 1024;
        for (a, b) in [(5 * MIB, 7 * MIB), (7 * MIB, 5 * MIB)] {
            assert_eq!(verify_working_set(Some((a, b)), Some(4 * MIB)), Ok(()));
            assert_eq!(working_set_miss(a, 8 * MIB + 1, b), 1);
            assert_eq!(working_set_miss(a, 4 * MIB - 1, b), 1);
        }
        assert_eq!(working_set_miss(40 * MIB, 42 * MIB, 40 * MIB), 0);
        assert_eq!(working_set_miss(40 * MIB, 42 * MIB + 1, 40 * MIB), 1);
        assert_eq!(working_set_miss(u64::MAX, u64::MAX, 0), 0);
    }

    #[test]
    fn unverified_residency_falls_back_without_permanently_disabling_native() {
        for (bounds, own) in [
            (None, Some(12)),
            (Some((1, 2)), None),
            (Some((1, 2)), Some(0)),
            (Some((1, 2)), Some(10_000_000)),
        ] {
            let reason = verify_working_set(bounds, own).unwrap_err();
            assert!(matches!(
                Source::failed(reason, Instant::now()),
                Source::RetryAt(_)
            ));
        }
    }

    #[test]
    fn batch_resizes_after_parsing_and_ignores_short_dips() {
        let mut b = Batch::default();
        grow(&mut b.words, INITIAL).unwrap();
        b.trim(512 * 1024 + 1, true);
        let retained = (512 * 1024 / 8) + 1 + SLACK;
        assert_eq!(b.words.len(), retained);
        assert!(b.words.capacity() < INITIAL);
        for _ in 0..29 {
            b.trim(128 * 1024, false);
        }
        assert_eq!(b.words.len(), retained);
        b.trim(512 * 1024, false);
        assert_eq!(b.small_scans, 0);
        for _ in 0..30 {
            b.trim(128 * 1024, false);
        }
        assert_eq!(b.words.len(), 128 * 1024 / 8 + SLACK);
        assert!(grow(&mut b.words, LIMIT + 1).is_none());
        assert!(grow(&mut b.words, 1).is_none());
    }
    #[test]
    fn native_query_grows_a_tiny_buffer_without_losing_identity() {
        let pid = std::process::id();
        let key = Key {
            pid,
            born: times(&open(pid, 0).unwrap()).unwrap().0,
        };
        let mut b = Batch {
            words: vec![0; 4],
            ..Default::default()
        };
        let rows = b.read(key, Vec::new()).unwrap();
        assert!(b.memory_verified);
        assert!(rows.iter().any(|r| r.key == key && r.threads > 0));
        assert!(b.words.len() > 4 && b.words.len() <= LIMIT);
    }
    #[test]
    fn temporary_failure_retries_but_invalid_results_stay_in_compatibility_mode() {
        let now = Instant::now();
        let retry = Source::failed(Failure::Unavailable, now);
        assert!(!retry.can_query(now + Duration::from_secs(29)));
        assert!(retry.can_query(now + Duration::from_secs(30)));
        let invalid = Source::failed(Failure::InvalidLayout, now);
        assert!(!invalid.can_query(now + Duration::from_secs(3600)));

        let mut c = Collector {
            mode: retry,
            ..Default::default()
        };
        let fallback = c.sample(Vec::new()).unwrap();
        assert!(fallback.fallback && c.batch.words.is_empty());
        c.mode = Source::RetryAt(now);
        let recovered = c.sample(fallback.rows).unwrap();
        assert!(!recovered.fallback);
        assert!(matches!(c.mode, Source::Native));
        assert!(recovered.rows.iter().any(|r| Some(r.key) == c.identity));

        // A PID alone must never validate a batch.
        c.identity.as_mut().unwrap().born = 0;
        assert!(c.sample(recovered.rows).unwrap().fallback);
        assert!(matches!(c.mode, Source::Compatibility));
        assert_eq!(c.batch.words.capacity(), 0);
    }
    #[test]
    fn invalid_offsets_fail_closed() {
        assert!(parse(&[0; 12], Key::default(), Vec::new()).is_none());
        let mut bytes = [0u8; 256];
        bytes[0] = 8;
        assert!(parse(&bytes, Key::default(), Vec::new()).is_none());
    }
    #[test]
    fn snapshot_storage_has_bounded_slack() {
        let key = Key { pid: 23, born: 42 };
        let mut bytes = vec![0u8; 256 * 641];
        for record in bytes.as_chunks_mut::<256>().0 {
            record[..4].copy_from_slice(&256u32.to_le_bytes());
            record[80] = 23;
            record[32] = 42;
        }
        bytes[640 * 256..640 * 256 + 4].fill(0);
        let initial = parse(&bytes, key, Vec::new()).unwrap();
        assert_eq!(initial.capacity(), 657);
        let rows = parse(&bytes, key, Vec::with_capacity(640)).unwrap();
        assert_eq!(rows.len(), 641);
        assert!(rows.capacity() <= 768);
        bytes[..4].fill(0);
        let rows = parse(&bytes[..256], key, rows).unwrap();
        assert!(rows.capacity() <= 129);
    }
    #[test]
    fn reused_storage_refreshes_name_metrics_and_identity() {
        let mut bytes = [0u8; 320];
        let name = "Ünicode.exe";
        let key = Key { pid: 23, born: 42 };
        bytes[80] = 23;
        bytes[32] = 42;
        bytes[4] = 7;
        bytes[40] = 4;
        bytes[48] = 5;
        bytes[144] = 87;
        bytes[96] = 37;
        bytes[100] = 3;
        bytes[200..208].copy_from_slice(&5_000_000_000u64.to_le_bytes());
        bytes[56] = (name.encode_utf16().count() * 2) as u8;
        let start = bytes.as_ptr() as usize + 256;
        bytes[64..72].copy_from_slice(&start.to_le_bytes());
        for (pair, unit) in bytes[256..]
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(name.encode_utf16())
        {
            pair.copy_from_slice(&unit.to_le_bytes());
        }
        let mut rows = parse(&bytes, key, Vec::new()).unwrap();
        let original = rows[0].name.as_ptr();
        rows[0].cpu = Some(90.);
        rows[0].peak = Some(91.);
        rows[0].hung = true;
        rows[0].pinned = true;
        rows.push(Row::default());
        bytes[4] = 9;
        let rows = parse(&bytes, key, rows).unwrap();
        assert_eq!(rows.len(), 1);
        let r = &rows[0];
        assert_eq!(
            r.details,
            Some(Details {
                handles: 37,
                session: 3,
                private_bytes: 5_000_000_000
            })
        );
        assert!(!r.hung);
        assert!(!r.pinned);
        assert_eq!(r.name.as_ptr(), original);
        assert_eq!(r.search, "ünicode.exe");
        assert_eq!(
            (r.threads, r.ticks, r.memory, r.cpu, r.peak),
            (9, Some(9), Some(87), None, None)
        );
        bytes[256] = b'X';
        let rows = parse(&bytes, key, rows).unwrap();
        assert_eq!(rows[0].search, "xnicode.exe");
        bytes[32] = 43;
        let next = Key { pid: 23, born: 43 };
        let rows = parse(&bytes, next, rows).unwrap();
        assert_eq!(rows[0].key, next);
        bytes[56] = 255;
        assert!(parse(&bytes, next, rows).is_none());
    }
    #[test]
    fn exits_reuse_only_matching_names_and_refresh_every_counter() {
        let mut bytes = [0u8; 320 * 4];
        for (i, r) in bytes.as_chunks_mut::<320>().0.iter_mut().enumerate() {
            if i < 3 {
                r[..4].copy_from_slice(&320u32.to_le_bytes());
            }
            r[80] = 10 + i as u8;
            r[32] = 42;
            r[56] = 2;
            let name = r.as_ptr() as usize + 256;
            r[64..72].copy_from_slice(&name.to_le_bytes());
            r[256] = b'A' + i as u8;
        }
        let key = Key { pid: 11, born: 42 };
        let mut spare = parse(&bytes, key, vec![]).unwrap();
        let name = spare[1].name.as_ptr();
        let search = spare[1].search.as_ptr();
        for r in &mut spare {
            r.age = Some(99);
            r.hung = true;
            r.pinned = true;
            r.io = Some([17, 18]);
            r.cpu = Some(85.);
        }
        // The first instance exits, the third changes name and the fourth
        // PID is reused. Only the second still has its original text.
        bytes[320 + 144] = 99;
        bytes[320 + 232] = 8;
        bytes[640 + 256] = b'X';
        bytes[960 + 32] = 43;
        bytes[960 + 256] = b'Y';
        let rows = parse_records(&bytes[320..], key, spare, true).unwrap();
        assert_eq!(rows.len(), 3);
        assert_eq!(rows[0].name.as_ptr(), name);
        assert_eq!(rows[0].search.as_ptr(), search);
        assert_eq!(rows[0].memory, Some(99));
        assert_eq!(rows[0].io, Some([8, 0]));
        assert_eq!(rows[2].key, Key { pid: 13, born: 43 });
        for (r, expected) in rows.iter().zip(["b", "x", "y"]) {
            assert_eq!(r.search, expected);
            assert!(!r.hung && !r.pinned && r.age.is_none() && r.cpu.is_none());
        }
    }

    #[test]
    fn both_collectors_agree_on_own_identity() {
        let pid = std::process::id();
        let h = open(pid, 0).unwrap();
        let key = Key {
            pid,
            born: times(&h).unwrap().0,
        };
        let mut c = Collector::default();
        let s = c.sample(Vec::new()).unwrap();
        assert!(!s.fallback);
        let me = s.rows.iter().find(|r| r.key == key).unwrap();
        let d = me.details.unwrap();
        assert!(d.handles > 0 && d.private_bytes > 0);
        let mut session = 0;
        assert_ne!(
            unsafe {
                windows_sys::Win32::System::RemoteDesktop::ProcessIdToSessionId(pid, &mut session)
            },
            0
        );
        assert_eq!(d.session, session);
        assert!(me.memory.unwrap() > 0 && me.threads > 0 && me.search.ends_with(".exe"));
        assert!(documented().unwrap().iter().any(|r| r.key == key));
        std::thread::sleep(std::time::Duration::from_millis(100));
        let s = c.sample(Vec::new()).unwrap();
        assert!(s.rows.iter().any(|r| r.key == key && r.cpu.is_some()));
        eprintln!(
            "{} processes, {} populated CPU readings",
            s.rows.len(),
            s.rows.iter().filter(|r| r.cpu.is_some()).count()
        );
    }
    // Diagnostic only. Report CPU separately from wall time, without asserting
    // a machine-dependent performance threshold in the functional tests.
    #[test]
    #[ignore]
    fn profile_collection() {
        let pid = std::process::id();
        let h = open(pid, 0).unwrap();
        let mut c = Collector::default();
        let mut view = crate::model::View::default();
        let sample = c.sample(Vec::new()).unwrap();
        eprintln!("{} rows, fallback = {}", sample.rows.len(), sample.fallback);
        let expected = Key {
            pid,
            born: times(&h).unwrap().0,
        };
        let mut buf = Vec::new();
        let mut used = query(&mut buf).unwrap().len();
        let mut spare = sample.rows;
        for (phase, reps) in [
            ("Windows query", 150),
            ("parse reused rows", 2000),
            ("parse fresh rows", 2000),
            ("collect and sort", 150),
        ] {
            let start = Instant::now();
            let cpu = times(&h).unwrap().1;
            for _ in 0..reps {
                match phase {
                    "Windows query" => {
                        used = std::hint::black_box(query(&mut buf).unwrap()).len();
                    }
                    "parse reused rows" | "parse fresh rows" => {
                        // The recorded pointers belong to this unmoved buffer.
                        let data = unsafe { std::slice::from_raw_parts(buf.as_ptr().cast(), used) };
                        let rows = if phase == "parse reused rows" {
                            std::mem::take(&mut spare)
                        } else {
                            Vec::new()
                        };
                        spare = std::hint::black_box(parse(data, expected, rows).unwrap());
                    }
                    _ => {
                        let next = c.sample(std::mem::take(&mut spare)).unwrap();
                        if let Some(old) = view.snap.replace(next) {
                            spare = old.rows;
                        }
                        view.rebuild();
                        std::hint::black_box(&view);
                    }
                }
            }
            let ms = (times(&h).unwrap().1 - cpu) as f64 / 10000.;
            eprintln!(
                "{phase}: {:.3} ms CPU, {:.3} ms wall per iteration",
                ms / reps as f64,
                start.elapsed().as_secs_f64() * 1000. / reps as f64
            );
        }
    }
}
