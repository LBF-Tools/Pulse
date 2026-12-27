use super::*;

fn row(pid: u32, parent: u32, born: u64) -> Row {
    Row {
        key: Key { pid, born },
        parent,
        name: "example.exe".into(),
        cpu: Some(1.25),
        memory: Some(pid as u64 * 1024),
        io: Some([10, 20]),
        ..Default::default()
    }
}
fn sample() -> Snapshot {
    Snapshot {
        rows: vec![
            row(10, 2, 30),
            row(13, 11, 45),
            row(11, 10, 35),
            row(12, 10, 12),
            row(14, 3, 33),
        ],
        cpu: None,
        ram: None,
        at: Instant::now(),
        fallback: false,
    }
}

#[test]
fn nested_totals_ignore_other_trees_and_recycled_parent_ids() {
    let mut s = sample();
    let mut v = Family::new(&s.rows[0], &s);
    assert_eq!(v.members, [1, 2, 0]);
    assert_eq!(
        v.totals.map(|r| r.value),
        [Some(3.75), Some(34. * 1024.), Some(30.), Some(60.)]
    );
    s.rows.reverse();
    s.rows.push(row(15, 13, 48));
    v.update(&s);
    assert_eq!(v.members.len(), 4);
    assert_eq!(v.totals[1].value, Some(49. * 1024.));
    assert_eq!(v.totals[0].value, Some(5.));
    assert!(!v.uncertain);
}

#[test]
fn missing_and_partial_metrics_are_distinct_from_zero() {
    let mut s = sample();
    for row in &mut s.rows {
        row.io = None;
        row.cpu = Some(0.);
    }
    s.rows[1].cpu = None;
    let mut v = Family::new(&s.rows[0], &s);
    assert_eq!(v.totals[0].label(0), "≥0.0%");
    assert_eq!(v.totals[2].label(2), "—");
    assert_eq!(v.history.back().unwrap().1[0], None);
    s.rows[0].io = Some([0, 1024]);
    v.update(&s);
    assert_eq!(v.totals[2].label(2), "≥0 B/s");
    assert_eq!(v.totals[3].label(3), "≥1.0 KiB/s");
    assert!(!v.totals[1].partial);
    s.rows.push(row(15, 11, 0));
    s.rows.push(row(16, 10, 30));
    v.update(&s);
    assert_eq!(v.members.len(), 3);
    assert!(v.uncertain && v.totals[1].partial);
}

#[test]
fn selection_tracks_birth_time_and_never_switches_after_exit() {
    let mut s = sample();
    let mut v = Family::new(&s.rows[0], &s);
    let initial = v.selection;
    s.rows[0].memory = Some(1 << 32);
    v.update(&s);
    assert_eq!(v.selected, Some(1));
    assert_eq!(v.selection, initial);
    v.sort = 2;
    v.rank(&s.rows);
    assert_eq!(v.selected, Some(2));
    assert_eq!(v.first(2), 2);
    s.rows[1].key.born += 1;
    v.update(&s);
    assert_eq!(v.selected, None);
    assert_eq!(v.selection, None);
    s.rows[0].key.born += 1;
    v.update(&s);
    assert!(v.members.is_empty());
    assert!(v.totals.iter().all(|r| r.value.is_none()));
}

#[test]
fn history_is_bounded_and_breaks_across_long_gaps() {
    let mut s = sample();
    let mut v = Family::new(&s.rows[0], &s);
    for _ in 0..400 {
        s.at += Duration::from_millis(100);
        v.update(&s);
    }
    assert_eq!(v.history.len(), 128);
    for _ in 0..65 {
        s.at += Duration::from_secs(1);
        v.update(&s);
    }
    assert_eq!(v.history.len(), 61);
    s.at += Duration::from_secs(9);
    v.update(&s);
    assert_eq!(v.history.len(), 1);
}

#[test]
fn deep_trees_use_an_iterative_walk() {
    let mut s = sample();
    s.rows = (1..=5000)
        .rev()
        .map(|pid| row(pid, pid - 1, pid as u64))
        .collect();
    let v = Family::new(s.rows.last().unwrap(), &s);
    assert_eq!(v.members.len(), 5000);
    assert_eq!(v.totals[3].value, Some(100000.));
}
