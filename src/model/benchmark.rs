use super::*;
use std::hint::black_box;

// A headless, wall-clock companion to the interactive Churn suite. Exercise
// the production worker and projection with real child lifetimes on CI.
// The child reads only its parent pipe and exits naturally when it closes.
#[test]
#[ignore = "two hours of live worker snapshots and disposable child processes"]
fn live_worker_churn() {
    use crate::workers::{Pace, Workers};
    use std::{
        io::Read,
        os::windows::process::CommandExt,
        process::{Command, Stdio},
    };
    use windows_sys::Win32::System::{ProcessStatus::*, Threading::*};

    if std::env::var_os("PULSE_CHURN_CHILD").is_some() {
        assert_eq!(std::io::stdin().read(&mut [0]).unwrap(), 0);
        return;
    }

    fn resources(cycles: usize, scans: usize, elapsed: Duration) {
        let mut handles = 0;
        let mut memory = PROCESS_MEMORY_COUNTERS_EX::default();
        let size = size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32;
        unsafe {
            let process = GetCurrentProcess();
            assert_ne!(GetProcessHandleCount(process, &mut handles), 0);
            assert_ne!(
                K32GetProcessMemoryInfo(process, std::ptr::from_mut(&mut memory).cast(), size),
                0
            );
        }
        println!(
            "{:.1} s | {cycles} cycles | {scans} snapshots | private {:.2} MiB | handles {handles}",
            elapsed.as_secs_f64(),
            memory.PrivateUsage as f64 / 1048576.
        );
    }

    let quick = std::env::var_os("PULSE_CHURN_QUICK").is_some();
    let (cycles, interval) = if quick { (6, 5) } else { (240, 30) };
    let mut scans = 0;
    let mut view = View::default();
    let mut exits = exits::ExitLog::default();
    let worker = Workers::start(Some(Pace::Live));
    let mut previous = None;
    let mut periods = Vec::new();
    let mut receive = |view: &mut View, scans: &mut usize| {
        let start = Instant::now();
        let sample = loop {
            if let Some(packet) = worker.sample.lock().unwrap().take() {
                break packet;
            }
            assert!(start.elapsed() < Duration::from_secs(30), "worker stopped");
            std::thread::sleep(Duration::from_millis(25));
        };
        // Measure scan starts directly, excluding the short startup delta.
        if let Some(last) = previous.replace(sample.started) {
            if *scans >= 2 {
                periods.push(sample.started.duration_since(last));
            }
        }
        let next = sample.snapshot.expect("live scan failed");
        exits.observe(view.snap.as_ref(), &next);
        if let Some(old) = view.snap.replace(next) {
            *worker.spare.lock().unwrap() = old.rows;
        }
        view.rebuild();
        *scans += 1;
    };
    receive(&mut view, &mut scans);
    let start = Instant::now();
    resources(0, scans, start.elapsed());
    for cycle in 1..=cycles {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args([
                "--ignored",
                "--exact",
                "model::benchmark::live_worker_churn",
            ])
            .env("PULSE_CHURN_CHILD", "1")
            .creation_flags(CREATE_NO_WINDOW)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let pid = child.id();
        let born = crate::collect::times(&crate::collect::open(pid, 0).unwrap())
            .unwrap()
            .0;
        let target = Identity::Process(Key { pid, born });
        view.filter = format!("pid:{pid}");
        view.refilter();
        let limit = Instant::now() + Duration::from_secs(30);
        while view.find(&target).is_none() {
            assert!(Instant::now() < limit, "child missing at cycle {cycle}");
            receive(&mut view, &mut scans);
        }
        assert_eq!(view.order.len(), 1);
        assert_eq!(view.identity(0).as_ref(), Some(&target));
        assert!(view.row(0).unwrap().actionable());
        assert!(child.try_wait().unwrap().is_none());
        drop(child.stdin.take());
        assert!(child.wait().unwrap().success());
        let ended = Instant::now();
        drop(child);
        // A sample begun before exit is allowed to contain that instance.
        // Re-evaluate the exact key after the next fresh scan and on clear.
        loop {
            receive(&mut view, &mut scans);
            if view.snap.as_ref().unwrap().at >= ended && view.find(&target).is_none() {
                break;
            }
            assert!(
                ended.elapsed() < Duration::from_secs(30),
                "stale selection at cycle {cycle}"
            );
        }
        view.filter.clear();
        view.refilter();
        assert!(!view.order.is_empty());
        let until = Duration::from_secs(cycle as u64 * interval);
        while start.elapsed() < until {
            assert_eq!(view.find(&target), None);
            receive(&mut view, &mut scans);
        }
        assert_eq!(view.find(&target), None);
        if quick || cycle % 10 == 0 {
            resources(cycle, scans, start.elapsed());
        }
    }
    assert!(
        scans as u64 >= cycles as u64 * interval * 9 / 10,
        "interrupted sampling"
    );
    periods.sort_unstable();
    let n = periods.len();
    let millis = |d: Duration| d.as_secs_f64() * 1000.;
    println!(
        "{n} steady intervals | mean {:.3} ms | p95 {:.3} ms | max {:.3} ms | over 1.1 s {}",
        millis(periods.iter().sum()) / n as f64,
        millis(periods[(n * 95).div_ceil(100) - 1]),
        millis(periods[n - 1]),
        periods
            .iter()
            .filter(|&&d| d > Duration::from_millis(1100))
            .count()
    );
    println!(
        "PASS {cycles} real child exits, no revived identities. Headless worker and model only."
    );
}

// Advance a synthetic clock. This exercises the real model but does not
// substitute for a wall-clock Windows handle and private-memory soak.
#[test]
#[ignore = "accelerated process churn, run with --release"]
fn replay_churn() {
    fn report(name: &str, mut values: Vec<Duration>) {
        values.sort_unstable();
        let us =
            |percent: usize| values[(percent * values.len()).div_ceil(100) - 1].as_secs_f64() * 1e6;
        println!(
            "{name}: {} samples, median {:.2} us, p95 {:.2} us, max {:.2} us",
            values.len(),
            us(50),
            us(95),
            us(100)
        );
    }
    let long = "long ".repeat(48);
    let names = [
        "host.exe",
        "برنامه.exe",
        "浏览器.exe",
        "host.exe",
        "editor.exe",
        long.as_str(),
    ];
    for n in [300usize, 1000, 5000] {
        let start = Instant::now();
        let mut at = start;
        let mut view = View::default();
        let mut deltas = Deltas::default();
        let mut exits = exits::ExitLog::default();
        let mut sort = Vec::new();
        let mut filter = Vec::new();
        let mut select = Vec::new();
        let mut rows: Vec<_> = (0..n)
            .map(|i| Row {
                name: names[i % names.len()].into(),
                search: names[i % names.len()].into(),
                key: Key {
                    pid: 1000 + i as u32,
                    born: 1,
                },
                ..Default::default()
            })
            .collect();
        let mut recycled = rows.clone();
        let mut elapsed = 0u64;
        let mut step = 0;
        while elapsed < 7200 {
            let gap = match step % 600 {
                599 => 8,
                598 => 7,
                _ => 1,
            };
            elapsed += gap;
            at += Duration::from_secs(gap);
            let slot = (step * 37) % n;
            let lost = rows[slot].key;
            rows[slot].key.born = 2 + step as u64;
            for (i, row) in rows.iter_mut().enumerate() {
                row.memory = Some((((i * 7919 + step) % 10007) as u64) << 12);
                row.ticks = (i != n - 1).then_some(elapsed * (i as u64 + 1));
                row.io = Some([elapsed, elapsed * 2]);
            }
            deltas.update(&mut rows, at, 4, None);
            assert!(
                rows[slot].cpu.is_none() && rows[slot].io.is_none() && rows[slot].peak.is_none()
            );
            assert!(rows[n - 1].cpu.is_none());
            assert_eq!(deltas.old.len(), n - 1);
            let stable = if slot == 0 { 1 } else { 0 };
            assert_eq!(rows[stable].cpu.is_some(), step > 0 && gap < 8);
            let kept = Identity::Process(rows[stable].key);
            let next = Snapshot {
                rows,
                at,
                cpu: None,
                ram: None,
                fallback: false,
            };
            exits.observe(view.snap.as_ref(), &next);
            assert!(exits.len() <= 60);
            assert_eq!(exits.len() == 0, step == 0 || gap >= 8);
            if let Some(old) = view.snap.replace(next) {
                recycled = old.rows;
            }
            view.sort = step % 4;
            view.desc = step % 8 < 4;
            let clock = Instant::now();
            view.rebuild();
            sort.push(clock.elapsed());
            assert_eq!(view.order.len(), n);
            // Independently check the whole projection, including ties and
            // unavailable CPU values, outside the timed operations.
            let snapshot = view.snap.as_ref().unwrap();
            assert!(view.order.windows(2).all(|pair| {
                let left = &snapshot.rows[pair[0]];
                let right = &snapshot.rows[pair[1]];
                let order = match view.sort {
                    0 => left.name.cmp(&right.name),
                    1 => left.key.pid.cmp(&right.key.pid),
                    2 => match (left.cpu, right.cpu) {
                        (Some(a), Some(b)) => a.total_cmp(&b),
                        (Some(_), None) => return true,
                        (None, Some(_)) => return false,
                        (None, None) => Ordering::Equal,
                    },
                    _ => left.memory.cmp(&right.memory),
                };
                match order {
                    Ordering::Less => !view.desc,
                    Ordering::Greater => view.desc,
                    Ordering::Equal => left.key < right.key,
                }
            }));
            let clock = Instant::now();
            let found = view.find(&kept).unwrap();
            select.push(clock.elapsed());
            assert_eq!(view.identity(found), Some(kept));
            assert_eq!(view.find(&Identity::Process(lost)), None);
            let term = names[step % 5];
            view.filter.push_str(term);
            let clock = Instant::now();
            view.refilter();
            filter.push(clock.elapsed());
            let expected = (0..n).filter(|i| names[i % names.len()] == term).count();
            assert_eq!(view.matches, expected);
            assert!((0..expected).all(|i| view.row(i).unwrap().name == term));
            view.filter.clear();
            // The spare buffer is one tick behind. Carry over the replaced
            // key so there is exactly one new process in the next snapshot.
            recycled[slot].key = view.snap.as_ref().unwrap().rows[slot].key;
            rows = std::mem::take(&mut recycled);
            step += 1;
        }
        println!("{n} rows, {elapsed} simulated seconds, {step} replacements");
        report("rebuild and sort", sort);
        report("filter", filter);
        report("locate selection", select);
    }
}

fn median_us(repeats: usize, mut run: impl FnMut()) -> f64 {
    run();
    let mut samples = [0.; 7];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..repeats {
            run();
        }
        *sample = start.elapsed().as_secs_f64() * 1e6 / repeats as f64;
    }
    samples.sort_unstable_by(f64::total_cmp);
    samples[3]
}

#[test]
#[ignore = "release benchmark, see README"]
fn profile_file_lookup() {
    // Use simulated misses to isolate scheduling from disk access and UI paints.
    for n in [500usize, 1_000, 5_000] {
        let rows = (1..=n)
            .map(|pid| Row {
                key: Key {
                    pid: pid as u32,
                    born: 1,
                },
                ..Default::default()
            })
            .collect();
        let mut view = View {
            snap: Some(Snapshot {
                rows,
                at: Instant::now(),
                cpu: None,
                ram: None,
                fallback: false,
            }),
            filter: "company:example".into(),
            ..Default::default()
        };
        view.rebuild();
        let cold = median_us(20_000 / n, || {
            view.file_text.clear();
            view.rebuild();
            while let Some((field, keys)) = view.file_batch() {
                black_box(view.accept_files(
                    field,
                    keys.into_iter().map(|k| (k, String::new())).collect(),
                ));
            }
            assert_eq!(view.file_text.len(), n);
        });
        let warm = median_us(100_000 / n, || {
            view.rebuild();
            assert!(view.file_batch().is_none());
        });
        println!("{n} rows, simulated unmatched file search, {cold:.2} us cold, {warm:.2} us cached refresh");
    }
}

#[test]
#[ignore = "release benchmark, see README"]
fn profile_alerts() {
    for n in [300usize, 1_000, 5_000] {
        let rows = (0..n)
            .map(|i| Row {
                cpu: Some(if i.is_multiple_of(137) { 5. } else { 0.1 }),
                memory: Some(((i * 13 % 525) as u64) << 20),
                ..Default::default()
            })
            .collect::<Vec<_>>();
        let limits = alerts::Limits {
            cpu: Some(5),
            memory_mib: Some(512),
        };
        let us = median_us(1_000_000 / n, || {
            black_box(black_box(limits).count(black_box(&rows)));
        });
        println!(
            "{n} rows, {} matches, {us:.3} us per alert count",
            limits.count(&rows)
        );
    }
}

#[test]
#[ignore = "release benchmark, see README"]
fn profile_view() {
    for n in [300usize, 1_000, 5_000] {
        let names = [
            "worker.exe",
            "browser.exe",
            "webview.exe",
            "service.exe",
            "host.exe",
            "editor.exe",
            "shell.exe",
            "server.exe",
        ];
        let rows = (0..n)
            .map(|i| {
                let name = names[i % names.len()];
                Row {
                    key: Key {
                        pid: 12345 + i as u32 * 4,
                        born: 1,
                    },
                    name: name.into(),
                    search: name.into(),
                    memory: Some((i as u64 * 7919) % 10007),
                    ..Default::default()
                }
            })
            .collect();
        let mut view = View {
            snap: Some(Snapshot {
                rows,
                at: Instant::now(),
                cpu: None,
                ram: None,
                fallback: false,
            }),
            ..Default::default()
        };
        let repeats = 60_000 / n;
        let mut build = |frozen| {
            view.set_frozen(frozen);
            median_us(repeats, || {
                view.snap.as_mut().unwrap().rows.rotate_left(1);
                view.rebuild();
                black_box(&view.order);
            })
        };
        let normal = build(false);
        let frozen = build(true);
        let mut type_query = |query: &str, expected: usize| {
            let elapsed = median_us(repeats, || {
                for i in 1..=query.len() {
                    view.filter.clear();
                    view.filter.push_str(&query[..i]);
                    view.refilter();
                    black_box(&view.order);
                }
                assert_eq!(view.matches, expected);
                view.filter.clear();
                view.refilter();
                black_box(&view.order);
            });
            assert_eq!(view.matches, n);
            elapsed
        };
        let name = type_query("worker.exe", n.div_ceil(names.len()));
        let pid = type_query("12345", 1);
        view.filter = "worker.exe pid>=12345 mem<1mib".into();
        let combined = median_us(repeats, || {
            view.refilter();
            black_box(&view.order);
        });
        assert_eq!(view.matches, n.div_ceil(names.len()));
        // Measure the extra history work separately from collection and sorting.
        let mut history = spikes::Log::default();
        let snapshot = view.snap.as_mut().unwrap();
        for (i, row) in snapshot.rows.iter_mut().enumerate() {
            row.cpu = Some(((i * 197) % 101) as f64 / n as f64);
        }
        let interval = Duration::from_secs(1);
        let history_us = median_us(repeats.max(100), || {
            snapshot.at += interval;
            history.record(black_box(snapshot), Some(interval));
            black_box(&history);
        });
        // Isolate filter work from baseline capture, projection and painting.
        // Every fourth process grows and all others keep their original reading.
        for row in &mut snapshot.rows {
            row.details = Some(Details {
                handles: 0,
                session: 1,
                private_bytes: 32 << 20,
            });
        }
        view.reset_baseline();
        for row in view.snap.as_mut().unwrap().rows.iter_mut().step_by(4) {
            row.details.as_mut().unwrap().private_bytes += 16 << 20;
        }
        view.filter = "privatedelta>=10mib".into();
        view.rebuild();
        let growth = median_us(repeats, || {
            view.refilter();
            black_box(&view.order);
        });
        assert_eq!(view.matches, n.div_ceil(4));
        eprintln!(
            "{n} rows (us)  rebuild {normal:.2}  frozen {frozen:.2}  name {name:.2}  PID {pid:.2}  combined pass {combined:.2}  growth pass {growth:.2}  CPU history {history_us:.2}"
        );
    }
}

#[test]
#[ignore = "release benchmark, see README"]
fn profile_list_refresh() {
    for n in [500usize, 1_000, 5_000] {
        let rows = (0..n)
            .map(|i| Row {
                key: Key {
                    pid: (i + 1) as u32,
                    born: 1,
                },
                name: "host.exe".into(),
                search: "host.exe".into(),
                memory: Some(((i * 7919) % 10007) as u64 * 4096),
                ..Default::default()
            })
            .collect();
        let mut v = View {
            snap: Some(Snapshot {
                rows,
                at: Instant::now(),
                cpu: None,
                ram: None,
                fallback: false,
            }),
            ..Default::default()
        };
        v.rebuild();
        let mut step = 0;
        for kind in ["steady", "light churn", "reindexed"] {
            let time = median_us(500_000 / n, || {
                let rows = &mut v.snap.as_mut().unwrap().rows;
                match kind {
                    "steady" => {}
                    "light churn" => {
                        // Move one percent of working sets by 16 pages.
                        for i in (step % 100..n).step_by(100) {
                            rows[i].memory = rows[i].memory.map(|m| m ^ (16 * 4096));
                        }
                    }
                    _ => rows.rotate_left(1),
                }
                step += 1;
                v.rebuild();
                black_box(&v.order);
            });
            assert_eq!(v.order.len(), n);
            let rows = &v.snap.as_ref().unwrap().rows;
            assert!(v
                .order
                .windows(2)
                .all(|p| rows[p[0]].memory >= rows[p[1]].memory));
            eprintln!("{n:4} rows {kind:12} {time:.2} us per List rebuild");
        }
    }
}
