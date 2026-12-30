//! Optional local collector comparison. Only aggregate counts and timings
//! are printed. PDH and WTS are lower bounds before identity verification.
use super::*;
use std::{
    hint::black_box,
    ptr::{null, null_mut},
};
use windows_sys::Win32::System::{Performance::*, RemoteDesktop::*};

struct Counters {
    query: PDH_HQUERY,
    counters: [PDH_HCOUNTER; 6],
    buf: Vec<u64>,
}

impl Drop for Counters {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.query);
        }
    }
}

impl Counters {
    fn open() -> Result<Self, u32> {
        let mut query = null_mut();
        let status = unsafe { PdhOpenQueryW(null(), 0, &mut query) };
        if status != 0 {
            return Err(status);
        }
        let mut pdh = Self {
            query,
            counters: [null_mut(); 6],
            buf: vec![0; 128 * 1024],
        };
        let fields = [
            "Process ID",
            "% Processor Time",
            "Working Set",
            "Thread Count",
            "Creating Process ID",
            "Elapsed Time",
        ];
        for (counter, field) in pdh.counters.iter_mut().zip(fields) {
            let path: Vec<u16> = format!(r"\Process V2(*)\{field}")
                .encode_utf16()
                .chain(Some(0))
                .collect();
            let status = unsafe { PdhAddEnglishCounterW(query, path.as_ptr(), 0, counter) };
            if status != 0 {
                return Err(status);
            }
        }
        Ok(pdh)
    }

    fn read(&mut self) -> Result<usize, u32> {
        let status = unsafe { PdhCollectQueryData(self.query) };
        if status != 0 {
            return Err(status);
        }
        let mut least = usize::MAX;
        for (i, &counter) in self.counters.iter().enumerate() {
            let mut count = 0;
            let mut required = 0;
            let status =
                unsafe { PdhGetRawCounterArrayW(counter, &mut required, &mut count, null_mut()) };
            if status != PDH_MORE_DATA || required == 0 {
                return Err(status);
            }
            if required > 32 * 1024 * 1024 {
                return Err(PDH_MORE_DATA);
            }
            let words = (required as usize).div_ceil(8) * 2;
            if words > self.buf.len() {
                self.buf.resize(words, 0);
            }
            loop {
                let mut size = (self.buf.len() * 8) as u32;
                let status = unsafe {
                    PdhGetRawCounterArrayW(
                        counter,
                        &mut size,
                        &mut count,
                        self.buf.as_mut_ptr().cast(),
                    )
                };
                if status == PDH_MORE_DATA && self.buf.len() < 8 * 1024 * 1024 {
                    self.buf.resize(self.buf.len() * 2, 0);
                    continue;
                }
                if status != 0 {
                    return Err(status);
                }
                break;
            }
            // Only inspect the inline records, never follow instance names.
            let n = count as usize;
            assert!(n <= self.buf.len() * 8 / size_of::<PDH_RAW_COUNTER_ITEM_W>());
            let items = unsafe {
                std::slice::from_raw_parts(self.buf.as_ptr().cast::<PDH_RAW_COUNTER_ITEM_W>(), n)
            };
            let mut valid = 0;
            let mut found = false;
            for item in items {
                let v = item.RawValue;
                if matches!(v.CStatus, PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA) {
                    valid += 1;
                    found |= black_box(v.FirstValue) == std::process::id() as i64;
                }
            }
            if valid == 0 || (i == 0 && !found) {
                return Err(PDH_NO_DATA);
            }
            least = least.min(valid);
        }
        Ok(least)
    }
}

fn wts() -> Result<usize, u32> {
    let mut level = 1;
    let mut data = null_mut();
    let mut count = 0;
    // WTS_CURRENT_SERVER_HANDLE and WTS_ANY_SESSION, local machine only.
    unsafe {
        if WTSEnumerateProcessesExW(null_mut(), &mut level, u32::MAX, &mut data, &mut count) == 0 {
            return Err(GetLastError());
        }
        let mut rows = 0;
        let mut found = false;
        if level == 1 && !data.is_null() {
            for r in std::slice::from_raw_parts(data.cast::<WTS_PROCESS_INFO_EXW>(), count as usize)
            {
                if r.ProcessId == 0 {
                    continue;
                }
                black_box((
                    r.KernelTime,
                    r.UserTime,
                    r.WorkingSetSize,
                    r.NumberOfThreads,
                ));
                found |= r.ProcessId == std::process::id();
                rows += 1;
            }
        }
        WTSFreeMemoryExW(WTSTypeProcessInfoLevel1, data.cast(), count);
        if !found {
            return Err(ERROR_NOT_FOUND);
        }
        Ok(rows)
    }
}

// A lower bound for approaches that cache handles and enumerate PIDs on
// each tick. This returns neither creation times nor any resource counters.
fn process_ids(buffer: &mut Vec<u32>) -> usize {
    loop {
        let capacity = u32::try_from(size_of_val(buffer.as_slice())).unwrap();
        let mut bytes = 0;
        // SAFETY: the initialized buffer has capacity bytes of writable space.
        assert_ne!(
            unsafe { K32EnumProcesses(buffer.as_mut_ptr(), capacity, &mut bytes) },
            0
        );
        assert!(bytes <= capacity && bytes.is_multiple_of(4));
        if bytes < capacity {
            let n = bytes as usize / 4;
            assert!(buffer[..n].contains(&std::process::id()));
            return n;
        }
        // A completely filled buffer may have truncated the result.
        assert!(!buffer.is_empty() && buffer.len() < 1 << 20);
        buffer.resize(buffer.len() * 2, 0);
    }
}

// Model early exits without launching processes or moving the record buffer.
// The spare has extra rows ahead of the survivors, as it would after exits.
#[test]
#[ignore]
fn profile_row_reuse() {
    let count = 512;
    let key = Key { pid: 1, born: 1 };
    let mut bytes = vec![0u8; count * 320];
    for (i, record) in bytes.as_chunks_mut::<320>().0.iter_mut().enumerate() {
        let pid = i as u32 + 1;
        if i + 1 < count {
            record[..4].copy_from_slice(&320u32.to_le_bytes());
        }
        record[80..84].copy_from_slice(&pid.to_le_bytes());
        record[32] = 1;
        let name = format!("Process-{pid:04}.exe");
        record[56] = (name.len() * 2) as u8;
        let ptr = record.as_ptr() as usize + 256;
        record[64..72].copy_from_slice(&ptr.to_le_bytes());
        for (pair, ch) in record[256..]
            .as_chunks_mut::<2>()
            .0
            .iter_mut()
            .zip(name.encode_utf16())
        {
            pair.copy_from_slice(&ch.to_le_bytes());
        }
    }
    let mut rows = parse(&bytes, key, Vec::new()).unwrap();
    for gap in [0, 1, 4] {
        let mut results = Vec::new();
        for _ in 0..9 {
            let mut elapsed = Duration::ZERO;
            for _ in 0..500 {
                for _ in 0..gap {
                    rows.insert(0, Row::default());
                }
                let start = Instant::now();
                rows = black_box(parse(black_box(&bytes), key, rows).unwrap());
                elapsed += start.elapsed();
            }
            results.push(elapsed);
        }
        results.sort_unstable();
        assert_eq!(rows.len(), count);
        assert!(rows
            .iter()
            .enumerate()
            .all(|(i, r)| r.search == format!("process-{:04}.exe", i + 1)));
        eprintln!(
            "{count} rows, {gap} leading exits: {:.2} us/parse",
            results[4].as_secs_f64() * 1_000_000. / 500.
        );
    }
}
// Read both modes together. Individual calls can be shorter than the Windows
// accounting interval, so report aggregate costs over a whole trial or batch.
fn thread_times() -> (u64, u64) {
    let [mut c, mut e, mut k, mut u] = [FILETIME::default(); 4];
    assert_ne!(
        unsafe { GetThreadTimes(GetCurrentThread(), &mut c, &mut e, &mut k, &mut u) },
        0
    );
    (filetime(k), filetime(u))
}

fn thread_delta(start: (u64, u64)) -> (u64, u64) {
    let end = thread_times();
    (end.0 - start.0, end.1 - start.1)
}

// Run each adapter in its own test process. Compare identical full scans,
// including system readings and deltas. Keep resource probes out of the
// collector's thread CPU and wall-clock measurements as far as practical.
fn fixed_rate_profile(compatibility: bool) {
    fn resources() -> (usize, u32) {
        let mut counters = PROCESS_MEMORY_COUNTERS_EX::default();
        let mut handles = 0;
        unsafe {
            let this = GetCurrentProcess();
            assert_ne!(GetProcessHandleCount(this, &mut handles), 0);
            assert_ne!(
                K32GetProcessMemoryInfo(
                    this,
                    std::ptr::from_mut(&mut counters).cast(),
                    size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
                ),
                0
            );
        }
        (counters.PrivateUsage, handles)
    }

    let adapter = if compatibility { "Win32" } else { "native" };
    let mut collector = Collector::default();
    if compatibility {
        collector.mode = Source::Compatibility;
    }
    let mut spare = collector.sample(Vec::new()).unwrap().rows;
    let mut durations = Vec::with_capacity(120);
    let mut rows = 0;
    let mut known = 0;
    let mut metrics = 0;
    let baseline = resources();
    let mut peak = baseline;
    let system_start = SystemSample::read().cpu;
    let cpu = thread_times();
    let start = Instant::now();
    for tick in 1..=120 {
        let due = start + Duration::from_secs(tick);
        std::thread::sleep(due.saturating_duration_since(Instant::now()));
        assert!(due.elapsed() < Duration::from_secs(1), "missed tick {tick}");
        let before = Instant::now();
        let snapshot = collector.sample(spare).expect("collector failed");
        durations.push(before.elapsed());
        assert_eq!(snapshot.fallback, compatibility, "collector changed");
        spare = snapshot.rows;
        let mut own = false;
        for r in &spare {
            rows += 1;
            known += usize::from(r.key.born != 0);
            if r.key.born != 0 && r.cpu.is_some() && r.memory.is_some() {
                metrics += 1;
                own |= r.key.pid == std::process::id();
            }
        }
        assert!(own, "missing own CPU or working set at tick {tick}");
        let (bytes, handles) = resources();
        peak.0 = peak.0.max(bytes);
        peak.1 = peak.1.max(handles);
    }
    let (kernel, user) = thread_delta(cpu);
    let seconds = start.elapsed().as_secs_f64();
    let system_end = SystemSample::read().cpu;
    let end = resources();
    durations.sort_unstable();
    let ms = |d: Duration| d.as_secs_f64() * 1000.;
    println!("{adapter} | 120 scans in {seconds:.3} s | {rows} rows | {known} verified | {metrics} with CPU and working set");
    match system_start
        .zip(system_end)
        .and_then(|(a, b)| crate::model::busy_percent(a, b))
    {
        Some(percent) => println!("Desktop CPU over the trial {percent:.2}%"),
        None => println!("Desktop CPU unavailable"),
    }
    println!(
        "Thread CPU {:.3} ms/s including checks (kernel {:.3}, user {:.3}) | scan wall ms p50 {:.3} p95 {:.3} max {:.3}",
        (kernel + user) as f64 / 10000. / seconds,
        kernel as f64 / 10000. / seconds,
        user as f64 / 10000. / seconds,
        ms(durations[59] + durations[60]) / 2.,
        ms(durations[113]),
        ms(durations[119])
    );
    println!(
        "Host private bytes start/peak/end {}/{}/{} | handles {}/{}/{}",
        baseline.0, peak.0, end.0, baseline.1, peak.1, end.1
    );
}

#[test]
#[ignore = "two minutes of isolated 1 Hz native collection"]
fn fixed_rate_native() {
    fixed_rate_profile(false);
}

#[test]
#[ignore = "two minutes of isolated 1 Hz Win32 collection"]
fn fixed_rate_win32() {
    fixed_rate_profile(true);
}

// Use the real cadence as a complement to compare_collectors' hot loop.
// Measure CPU continuously. Taking GetThreadTimes deltas around each short
// query loses accounting updates that land after the end of that interval.
// The timed loop only queries, checks the byte count and tracks elapsed time.
#[test]
#[ignore = "ten minutes of native process enumeration at one-second intervals"]
fn one_hz_native_cost() {
    let mut buffer = vec![0; INITIAL];
    let key = Key {
        pid: std::process::id(),
        born: times(&open(std::process::id(), 0).unwrap()).unwrap().0,
    };
    let rows = parse(query(&mut buffer).unwrap(), key, Vec::new()).unwrap();
    let process = open(key.pid, 0).unwrap();
    let mut elapsed = Vec::with_capacity(600);
    let mut low = usize::MAX;
    let mut high = 0;
    let start_process = times(&process).unwrap().1;
    let start_thread = thread_times();
    let start = Instant::now();
    for i in 1..=600 {
        let next = start + Duration::from_secs(i);
        std::thread::sleep(next.saturating_duration_since(Instant::now()));
        assert!(next.elapsed() < Duration::from_secs(1), "missed tick {i}");
        let wall = Instant::now();
        let data = query(&mut buffer).unwrap();
        elapsed.push(wall.elapsed());
        assert!(data.len() >= 256);
        low = low.min(data.len());
        high = high.max(data.len());
        if i % 60 == 0 {
            let (kernel, user) = thread_delta(start_thread);
            let all = times(&process).unwrap().1 - start_process;
            println!(
                "{i} scans, {low}–{high} bytes, thread {:.3} CPU ms/query (kernel {:.3}, user {:.3}), process {:.3} CPU ms/query",
                (kernel + user) as f64 / (10000 * i) as f64,
                kernel as f64 / (10000 * i) as f64,
                user as f64 / (10000 * i) as f64,
                all as f64 / (10000 * i) as f64
            );
        }
    }
    let end = parse(query(&mut buffer).unwrap(), key, Vec::new()).unwrap();
    println!(
        "Verified rows before and after timing: {} and {}",
        rows.len(),
        end.len()
    );
    elapsed.sort_unstable();
    println!(
        "Native query wall time, median {:.3} ms, p95 {:.3} ms, max {:.3} ms",
        (elapsed[299] + elapsed[300]).as_secs_f64() * 500.,
        elapsed[569].as_secs_f64() * 1000.,
        elapsed[599].as_secs_f64() * 1000.
    );
}

// The system-wide comparison can catch a process allocating and freeing
// memory inside one bracket. Hold our own pages across each set of reads
// to check the native offset and units independently of other processes.
#[test]
#[ignore = "controlled working set comparison on a Windows desktop"]
fn held_working_set() {
    const MIB: u64 = 1024 * 1024;
    assert!(
        ram().unwrap().0 >= 512 * MIB,
        "insufficient available memory"
    );
    let pid = std::process::id();
    let process = open(pid, 0).unwrap();
    let key = Key {
        pid,
        born: times(&process).unwrap().0,
    };
    let mut collector = Collector::default();
    let mut spare = Vec::new();
    let mut native = || {
        spare = collector.native(std::mem::take(&mut spare)).unwrap();
        spare.iter().find(|r| r.key == key).unwrap().memory.unwrap()
    };
    let reference = || working_set(process.0).unwrap();
    for _ in 0..3 {
        native();
    }
    let base = reference();
    let mut pages = Vec::new();
    for step in 0..=3 {
        if step > 0 {
            let mut chunk = vec![0u8; 4 * MIB as usize];
            for byte in chunk.iter_mut().step_by(4096) {
                *byte = step;
            }
            pages.push(chunk);
        }
        let mut worst = 0;
        for _ in 0..5 {
            let before = native();
            let mid = reference();
            let after = native();
            let miss = mid.abs_diff(mid.clamp(before.min(after), before.max(after)));
            worst = worst.max(miss);
            assert!(
                miss <= MIB,
                "held working set outside bracket by {miss} bytes"
            );
        }
        println!(
            "{} MiB held | 5 comparisons | largest miss {worst} bytes",
            step * 4
        );
    }
    assert!(reference() >= base + 8 * MIB, "growth was not resident");
    black_box(&pages);
}

// Invert the bracket for suspect rows only. Hold a verified handle across
// one shared native query. A missing instance is inconclusive, never a pass.
#[derive(Default, Debug, PartialEq)]
struct Rechecks {
    within: usize,
    repeated: usize,
    incomplete: usize,
}

fn recheck_memory(c: &mut Collector, suspects: &[Key]) -> Rechecks {
    let mut result = Rechecks {
        incomplete: suspects.len(),
        ..Default::default()
    };
    let handles: Vec<_> = suspects
        .iter()
        .filter_map(|&key| {
            let h = crate::actions::verified(key, PROCESS_SYNCHRONIZE).ok()?;
            Some((key, h))
        })
        .collect();
    if handles.is_empty() {
        return result;
    }
    let before: Vec<_> = handles.iter().map(|(_, h)| working_set(h.0)).collect();
    let rows = c.native(Vec::new()).unwrap();
    for ((key, h), a) in handles.into_iter().zip(before) {
        let Some((a, b)) = a.zip(working_set(h.0)) else {
            continue;
        };
        if unsafe { WaitForSingleObject(h.0, 0) } != WAIT_TIMEOUT {
            continue;
        }
        let Some(v) = rows.iter().find(|r| r.key == key).and_then(|r| r.memory) else {
            continue;
        };
        result.incomplete -= 1;
        if working_set_miss(a, v, b) == 0 {
            result.within += 1;
        } else {
            result.repeated += 1;
        }
    }
    result
}

#[test]
#[ignore = "controlled transient working set on a Windows desktop"]
fn transient_working_set() {
    use windows_sys::Win32::System::Memory::*;
    const SIZE: usize = 16 * 1024 * 1024;
    assert!(
        ram().unwrap().0 >= 512 * 1024 * 1024,
        "insufficient available memory"
    );
    let pid = std::process::id();
    let h = open(pid, 0).unwrap();
    let key = Key {
        pid,
        born: times(&h).unwrap().0,
    };
    let mut c = Collector::default();
    let mut rows = Vec::new();
    let mut sample = || {
        rows = c.native(std::mem::take(&mut rows)).unwrap();
        rows.iter().find(|r| r.key == key).unwrap().memory.unwrap()
    };
    sample();
    let before = sample();
    // SAFETY: touch one byte per page in our own committed allocation,
    // then release the whole region before the second native observation.
    let mid = unsafe {
        let p = VirtualAlloc(null(), SIZE, MEM_RESERVE | MEM_COMMIT, PAGE_READWRITE);
        assert!(!p.is_null());
        for i in (0..SIZE).step_by(4096) {
            p.cast::<u8>().add(i).write_volatile(1);
        }
        let mid = working_set(h.0);
        assert_ne!(VirtualFree(p, 0, MEM_RELEASE), 0);
        mid.unwrap()
    };
    let after = sample();
    let miss = working_set_miss(before, mid, after);
    assert!(miss > 0, "test spike did not cross the tolerance");
    let reused = Key {
        born: key.born + 1,
        ..key
    };
    let result = recheck_memory(&mut c, &[key, reused]);
    println!("16 MiB spike | {miss} bytes beyond tolerance | {result:?}");
    assert_eq!(
        result,
        Rechecks {
            within: 1,
            repeated: 0,
            incomplete: 1
        }
    );
}

// Compare only identities present on both sides of the documented scan.
// Emit aggregate counts so no process names or PIDs enter the test log.
#[test]
#[ignore = "one-second collector comparisons on the running desktop"]
fn bracket_collectors() {
    use std::collections::HashMap;
    let mut c = Collector::default();
    c.enable_io(true);
    let mut counts = [0usize; 3];
    let mut outside = [0usize; 3];
    let mut totals = [0usize; 3];
    let mut verified = [0usize; 3];
    let mut elapsed = [Duration::ZERO; 3];
    let rounds = std::env::var("PULSE_BRACKET_ROUNDS").map_or(10, |v| v.parse::<u64>().unwrap());
    assert!((10..=3600).contains(&rounds));
    let mut rechecks = Rechecks::default();
    let mut largest = 0;
    let start = Instant::now();
    for tick in 0..rounds {
        std::thread::sleep(
            (start + Duration::from_secs(tick)).saturating_duration_since(Instant::now()),
        );
        let t = Instant::now();
        let before = c.native(Vec::new()).unwrap();
        let mid = Instant::now();
        let reference = documented_rows(true).unwrap();
        let end = Instant::now();
        let after = c.native(Vec::new()).unwrap();
        elapsed[2] += end.elapsed();
        elapsed[1] += end - mid;
        elapsed[0] += mid - t;
        let index =
            |rows: Vec<Row>, i: usize, totals: &mut [usize; 3], verified: &mut [usize; 3]| {
                totals[i] += rows.len();
                let map: HashMap<_, _> = rows
                    .into_iter()
                    .filter(|r| r.key.born != 0)
                    .map(|r| (r.key, r))
                    .collect();
                verified[i] += map.len();
                map
            };
        let a = index(before, 0, &mut totals, &mut verified);
        let b = index(reference, 1, &mut totals, &mut verified);
        let z = index(after, 2, &mut totals, &mut verified);
        let mut own = false;
        let mut suspects = Vec::new();
        for (key, row) in b {
            let (Some(first), Some(last)) = (a.get(&key), z.get(&key)) else {
                continue;
            };
            if let (Some(l), Some(v), Some(h)) = (first.ticks, row.ticks, last.ticks) {
                counts[0] += 1;
                outside[0] += usize::from(!(l..=h).contains(&v));
                if key.pid == std::process::id() {
                    own = true;
                    assert!((l..=h).contains(&v));
                }
            }
            if let (Some(l), Some(v), Some(h)) = (first.io, row.io, last.io) {
                counts[1] += 1;
                outside[1] += usize::from((0..2).any(|i| !(l[i]..=h[i]).contains(&v[i])));
            }
            if let (Some(l), Some(v), Some(h)) = (first.memory, row.memory, last.memory) {
                // A working set may grow and shrink inside the bracket.
                counts[2] += 1;
                let miss = working_set_miss(l, v, h);
                if miss > 0 {
                    largest = largest.max(miss);
                    suspects.push(key);
                }
            }
        }
        assert!(own);
        outside[2] += suspects.len();
        let retry = recheck_memory(&mut c, &suspects);
        rechecks.within += retry.within;
        rechecks.repeated += retry.repeated;
        rechecks.incomplete += retry.incomplete;
    }
    for (i, label) in ["native before", "Win32", "native after"]
        .iter()
        .enumerate()
    {
        println!(
            "{label}: {} verified / {} total rows, mean {:.2} ms wall per scan",
            verified[i],
            totals[i],
            elapsed[i].as_secs_f64() * 1000. / rounds as f64
        );
    }
    for (i, label) in [
        "CPU time",
        "transfer totals",
        "working set (5% or 1 MiB tolerance)",
    ]
    .iter()
    .enumerate()
    {
        println!(
            "{label}: {} compared, {} outside bracket",
            counts[i], outside[i]
        );
        assert!(counts[i] >= rounds as usize);
    }
    println!("{rounds} rounds | largest excess {largest} bytes | {rechecks:?}");
    assert_eq!(
        rechecks.within + rechecks.repeated + rechecks.incomplete,
        outside[2]
    );
    assert_eq!(rechecks.repeated, 0);
    assert_eq!(outside[0], 0);
    assert_eq!(outside[1], 0);
}

#[test]
#[ignore]
fn compare_collectors() {
    let pid = std::process::id();
    let key = Key {
        pid,
        born: times(&open(pid, 0).unwrap()).unwrap().0,
    };
    let mut buf = Vec::new();
    let data = query(&mut buf).unwrap();
    let mut rows = parse(data, key, Vec::new()).unwrap();
    // Keep the original buffer stable. Image names point inside its records.
    let mut parsed = parse(data, key, Vec::new()).unwrap();
    let mut query_buffer = Vec::new();
    query(&mut query_buffer).unwrap();
    let mut batch = Batch::default();
    let _ = batch.read(key, Vec::new()).unwrap();
    eprintln!(
        "after first scan: {} bytes retained",
        batch.words.capacity() * 8
    );
    let valid = |r: &&Row| r.ticks.is_some() && r.memory.is_some() && r.key.born != 0;
    eprintln!(
        "native: {} bytes, {} of {} rows with times and memory",
        data.len(),
        rows.iter().filter(valid).count(),
        rows.len()
    );
    let fallback = documented().unwrap();
    eprintln!(
        "Tool Help: {} of {} rows with times and memory",
        fallback.iter().filter(valid).count(),
        fallback.len()
    );
    let mut pdh = Counters::open().and_then(|mut p| {
        p.read()?;
        Ok(p)
    });
    let mut ids = vec![0; 64];
    eprintln!(
        "EnumProcesses: {} PIDs before timing",
        process_ids(&mut ids)
    );
    let mut tests = vec![
        "EnumProcesses (PIDs only)",
        "native",
        "query only (bytes)",
        "parse only",
        "empty buffer",
        "seeded buffer",
        "Tool Help",
        "system counts",
    ];
    match &pdh {
        Ok(_) => tests.push("PDH Process V2"),
        Err(code) => eprintln!("PDH unavailable: {code:#x}"),
    }
    match wts() {
        Ok(_) => tests.push("WTS level 1"),
        Err(code) => eprintln!("WTS unavailable: {code:#x}"),
    }
    // Rotate batches to distribute desktop activity. Accumulate CPU time
    // across repetitions because GetThreadTimes uses coarse accounting.
    #[derive(Default)]
    struct Totals {
        kernel: u64,
        user: u64,
        elapsed: f64,
        calls: usize,
        last_count: usize,
    }
    let mut totals = std::collections::BTreeMap::<_, Totals>::new();
    for _ in 0..tests.len() {
        tests.rotate_left(1);
        for &name in &tests {
            let mut count = 0;
            let start = Instant::now();
            let cpu = thread_times();
            for _ in 0..12 {
                count = black_box(match name {
                    "EnumProcesses (PIDs only)" => process_ids(&mut ids),
                    "native" => {
                        rows = batch.read(key, rows).unwrap();
                        rows.len()
                    }
                    "query only (bytes)" => query(&mut query_buffer).unwrap().len(),
                    "parse only" => {
                        parsed = parse(black_box(data), key, parsed).unwrap();
                        parsed.len()
                    }
                    "empty buffer" => {
                        let mut fresh = Vec::new();
                        parse(query(&mut fresh).unwrap(), key, Vec::new())
                            .unwrap()
                            .len()
                    }
                    "seeded buffer" => Batch::default().read(key, Vec::new()).unwrap().len(),
                    "Tool Help" => documented().unwrap().len(),
                    "system counts" => {
                        let mut perf = PERFORMANCE_INFORMATION::default();
                        assert_ne!(
                            unsafe {
                                K32GetPerformanceInfo(
                                    &mut perf,
                                    size_of::<PERFORMANCE_INFORMATION>() as u32,
                                )
                            },
                            0
                        );
                        black_box(perf.ThreadCount);
                        perf.ProcessCount as usize
                    }
                    "PDH Process V2" => pdh.as_mut().unwrap().read().unwrap(),
                    "WTS level 1" => wts().unwrap(),
                    _ => unreachable!(),
                });
            }
            let (kernel, user) = thread_delta(cpu);
            let elapsed = start.elapsed().as_secs_f64();
            let total = totals.entry(name).or_default();
            total.kernel += kernel;
            total.user += user;
            total.elapsed += elapsed;
            total.calls += 12;
            total.last_count = count;
        }
    }
    for (name, total) in totals {
        let ms = |ticks: u64| ticks as f64 / 10000. / total.calls as f64;
        eprintln!(
            "{name}: {:.3} ms calling thread CPU (kernel {:.3}, user {:.3}), {:.3} ms wall, last count {}, n={}",
            ms(total.kernel + total.user),
            ms(total.kernel),
            ms(total.user),
            total.elapsed * 1000. / total.calls as f64,
            total.last_count,
            total.calls,
        );
    }
}
