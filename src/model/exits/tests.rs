use super::*;

fn snapshot(at: Instant, keys: &[(u32, u64)]) -> Snapshot {
    Snapshot {
        rows: keys
            .iter()
            .map(|&(pid, born)| Row {
                key: Key { pid, born },
                name: format!("Worker {pid}"),
                search: format!("worker {pid}"),
                cpu: Some(0.5),
                peak: Some(8.),
                memory: Some(1 << 30),
                ..Default::default()
            })
            .collect(),
        cpu: None,
        ram: None,
        at,
        fallback: false,
    }
}

#[test]
fn observed_exits_only_include_identifiable_missing_instances() {
    let at = Instant::now();
    let first = snapshot(at, &[(1, 1), (2, 2), (3, 3), (4, 0), (5, 5)]);
    let next = snapshot(at + Duration::from_secs(1), &[(2, 2), (3, 10), (5, 0)]);
    let mut log = ExitLog::default();
    assert!(!log.observe(None, &first));
    assert!(log.observe(Some(&first), &next));
    let keys: Vec<_> = log
        .entries
        .iter()
        .map(|e| (e.row.key.pid, e.row.key.born))
        .collect();
    assert_eq!(keys, [(1, 1), (3, 3)]);
    let third = snapshot(at + Duration::from_secs(2), &[(3, 10), (1, 1), (2, 2)]);
    assert!(log.observe(Some(&next), &third));
    assert_eq!(log.len(), 1);
    assert_eq!(log.entries[0].row.key, Key { pid: 3, born: 3 });
    assert_eq!(log.entries[0].label(2, third.at), "2 s ago");
    assert_eq!(log.entries[0].label(4, third.at), "0.5%");
    assert_eq!(log.entries[0].label(5, third.at), "8.0%");
}

#[test]
fn age_filter_uses_last_observation_even_after_pid_reuse() {
    let at = Instant::now();
    let mut first = snapshot(at, &[(9, 1)]);
    first.rows[0].age = Some(29);
    let mut next = snapshot(at + Duration::from_secs(2), &[(9, 2)]);
    next.rows[0].age = Some(0);
    let mut log = ExitLog::default();
    log.observe(Some(&first), &next);
    let mut list = ExitList {
        filter: "pid:9 age>=29s age<30s".into(),
        ..Default::default()
    };
    log.expire(at + Duration::from_secs(45));
    list.rebuild(&log);
    let entry = list.get(&log, 0).unwrap();
    assert_eq!(entry.row.key.born, 1);
    assert_eq!(entry.label(2, at + Duration::from_secs(45)), "45 s ago");
    assert_eq!(entry.row.label(12), "29s");
}

#[test]
fn provider_changes_pauses_and_missing_samples_reset_history() {
    let at = Instant::now();
    let initial = snapshot(at, &[(1, 1), (2, 2)]);
    let last = snapshot(at + Duration::from_secs(1), &[(2, 2)]);
    let mut log = ExitLog::default();
    for kind in 0..4 {
        log.observe(Some(&initial), &last);
        let mut next = snapshot(at + Duration::from_secs(2), &[]);
        let mut prev = snapshot(last.at, &[(2, 2)]);
        match kind {
            0 => prev.fallback = true,
            1 => next.fallback = true,
            2 => next.at = last.at + Duration::from_secs(8),
            _ => {}
        }
        assert!(log.observe((kind != 3).then_some(&prev), &next));
        assert_eq!(log.len(), 0);
    }
}

#[test]
fn history_is_bounded_and_expires_from_last_observation() {
    let at = Instant::now();
    let keys: Vec<_> = (1..=300).map(|i| (i, 1)).collect();
    let first = snapshot(at, &keys);
    let next = snapshot(at + Duration::from_secs(5), &[(301, 1)]);
    let last = snapshot(at + Duration::from_secs(6), &[]);
    let mut log = ExitLog::default();
    log.observe(Some(&first), &next);
    assert_eq!(log.len(), CAP);
    assert!(log.observe(Some(&next), &last));
    assert_eq!(log.len(), CAP);
    assert!(!log.expire(at + Duration::from_secs(59)));
    assert!(log.expire(at + WINDOW));
    assert_eq!(log.len(), 1);
    assert!(log.expire(next.at + WINDOW));
    assert_eq!(log.len(), 0);
}

#[test]
fn sorting_filtering_and_selection_use_the_closed_instance() {
    let at = Instant::now();
    let mut first = snapshot(at, &[(19, 1), (17, 1)]);
    first.rows[0].peak = None;
    let mut middle = snapshot(at + Duration::from_secs(1), &[(17, 2)]);
    middle.rows[0].peak = Some(2.);
    let last = snapshot(at + Duration::from_secs(2), &[]);
    let mut log = ExitLog::default();
    log.observe(Some(&first), &middle);
    log.observe(Some(&middle), &last);
    let mut list = ExitList::default();
    list.rebuild(&log);
    let newer = Key { pid: 17, born: 2 };
    assert_eq!(list.find(&log, newer), Some(0));
    list.sort = 5;
    list.rebuild(&log);
    assert_eq!(list.find(&log, newer), Some(1));
    assert_eq!(list.get(&log, 2).unwrap().row.key.pid, 19);
    list.filter = "worker pid:17 peak>=5% mem>=1gib".into();
    list.rebuild(&log);
    assert_eq!(list.len(), 1);
    assert_eq!(list.find(&log, newer), None);
    assert_eq!(list.get(&log, 0).unwrap().row.key.born, 1);
    list.filter = "peak>".into();
    list.rebuild(&log);
    assert_eq!(list.filter_kind, FilterKind::Invalid);
    assert_eq!(list.len(), 0);
    list.filter = "is:new".into();
    list.rebuild(&log);
    assert_eq!(list.filter_kind, FilterKind::Comparison);
    assert_eq!(list.len(), 0);
}

#[test]
#[ignore = "release benchmark"]
fn profile_exits() {
    use std::hint::black_box;
    for n in [500, 1000, 5000] {
        let keys: Vec<_> = (1..=n).map(|i| (i, 1)).collect();
        let now = Instant::now();
        let a = snapshot(now, &keys);
        let mut b = snapshot(now + Duration::from_secs(1), &keys);
        let mut log = ExitLog::default();
        for changed in [false, true] {
            if changed {
                b.rows.rotate_left(1);
            }
            let mut timings = [0.; 7];
            let reps = 300_000 / n;
            for batch in &mut timings {
                let start = Instant::now();
                for _ in 0..reps {
                    black_box(log.observe(Some(black_box(&a)), black_box(&b)));
                }
                *batch = start.elapsed().as_secs_f64() * 1e6 / f64::from(reps);
            }
            timings.sort_unstable_by(f64::total_cmp);
            assert_eq!(log.len(), 0);
            eprintln!(
                "{n} rows, reordered={changed}, {:.2} us per comparison",
                timings[3]
            );
        }
    }
}
