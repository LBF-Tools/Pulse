//! Optional, in-memory application totals. Each observation uses one snapshot.
use super::{Key, Snapshot};
use std::collections::HashMap;
use std::time::{Duration, Instant};

const LIMIT: usize = 1024;

#[derive(Default)]
pub struct Entry {
    pub name: String,
    pub folded: String,
    pub cpu: u64,
    pub peak: Option<u64>,
    pub private: Option<u64>,
    pub initial: Option<u64>,
    pub instances: usize,
    pub live: usize,
    pub last_seen: Option<Instant>,
    working: Option<u64>,
    measured: bool,
}
impl Entry {
    pub fn change(&self) -> Option<i128> {
        if self.live == 0 {
            return None;
        }
        Some(i128::from(self.private?) - i128::from(self.initial?))
    }
    pub fn time(&self) -> String {
        if !self.measured {
            return "—".into();
        }
        let ms = self.cpu / 10_000;
        format!("{}:{:02}.{:03}", ms / 60000, ms / 1000 % 60, ms % 1000)
    }
    pub fn has_time(&self) -> Option<u64> {
        self.measured.then_some(self.cpu)
    }
}

#[derive(Default)]
pub struct Log {
    pub entries: Vec<Entry>,
    names: HashMap<String, usize>,
    prior: HashMap<Key, (usize, Option<u64>)>,
    current: HashMap<Key, (usize, Option<u64>)>,
    pub start: Option<Instant>,
    pub at: Option<Instant>,
    pub limited: bool,
    pub unknown: usize,
}
impl Log {
    pub fn observe(&mut self, snapshot: &Snapshot) {
        self.start.get_or_insert(snapshot.at);
        let continuous = self
            .at
            .replace(snapshot.at)
            .is_some_and(|at| snapshot.at.saturating_duration_since(at) < Duration::from_secs(8));
        self.unknown = 0;
        for e in &mut self.entries {
            e.live = 0;
            e.working = Some(0);
            e.private = Some(0);
        }
        self.current.clear();
        for r in &snapshot.rows {
            if r.key.born == 0 {
                self.unknown += 1;
                continue;
            }
            let i = if let Some(&id) = self.names.get(&r.search) {
                id
            } else {
                if self.entries.len() >= LIMIT {
                    self.limited = true;
                    continue;
                }
                let id = self.entries.len();
                self.names.insert(r.search.clone(), id);
                self.entries.push(Entry {
                    name: r.name.clone(),
                    folded: r.search.clone(),
                    working: Some(0),
                    private: Some(0),
                    ..Default::default()
                });
                id
            };
            let e = &mut self.entries[i];
            e.live += 1;
            e.working = e.working.zip(r.memory).and_then(|(a, b)| a.checked_add(b));
            e.private = e
                .private
                .zip(r.details)
                .and_then(|(a, b)| a.checked_add(b.private_bytes));
            if let Some((_, ticks)) = self.prior.get(&r.key).filter(|(index, _)| *index == i) {
                if continuous {
                    if let Some(delta) = r
                        .ticks
                        .zip(*ticks)
                        .and_then(|(new, old)| new.checked_sub(old))
                    {
                        e.cpu = e.cpu.saturating_add(delta);
                        e.measured = true;
                    }
                }
            } else {
                e.instances += 1;
            }
            self.current.insert(r.key, (i, r.ticks));
        }
        std::mem::swap(&mut self.prior, &mut self.current);
        for e in &mut self.entries {
            if e.live == 0 {
                e.private = None;
                continue;
            }
            if e.last_seen.is_none() {
                e.initial = e.private;
            }
            e.peak = e.peak.max(e.working);
            e.last_seen = Some(snapshot.at);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Details, Row};
    fn row(pid: u32, born: u64, name: &str, ticks: u64, bytes: u64) -> Row {
        Row {
            key: Key { pid, born },
            name: name.into(),
            search: name.to_lowercase(),
            ticks: Some(ticks),
            memory: Some(bytes),
            details: Some(Details {
                handles: 1,
                private_bytes: bytes,
                session: 1,
            }),
            ..Default::default()
        }
    }
    fn snap(at: Instant, rows: Vec<Row>) -> Snapshot {
        Snapshot {
            at,
            rows,
            cpu: None,
            ram: None,
            fallback: false,
        }
    }
    #[test]
    fn totals_exclude_prior_runtime_and_pid_reuse() {
        let start = Instant::now();
        let mut log = Log::default();
        log.observe(&snap(
            start,
            vec![row(10, 4, "a.exe", 800, 40), row(11, 7, "A.exe", 600, 50)],
        ));
        assert_eq!(log.entries.len(), 1);
        assert_eq!(log.entries[0].has_time(), None);
        log.observe(&snap(
            start + Duration::from_secs(1),
            vec![row(10, 4, "a.exe", 810, 60), row(11, 8, "a.exe", 900, 40)],
        ));
        let e = &log.entries[0];
        assert_eq!(
            (e.cpu, e.live, e.instances, e.peak, e.change()),
            (10, 2, 3, Some(100), Some(10))
        );
        log.observe(&snap(start + Duration::from_secs(2), vec![]));
        let e = &log.entries[0];
        assert_eq!(
            (e.cpu, e.live, e.peak, e.change()),
            (10, 0, Some(100), None)
        );
        log.observe(&snap(
            start + Duration::from_secs(3),
            vec![row(11, 9, "a.exe", 1200, 12)],
        ));
        assert_eq!(log.entries[0].change(), Some(-78));
        assert_eq!(log.entries[0].instances, 4);
    }
    #[test]
    fn missing_metrics_gaps_and_counter_resets_are_not_charged() {
        let start = Instant::now();
        let mut log = Log::default();
        for (i, ticks) in [(0, 80), (9, 100), (10, 50), (11, 10_050)] {
            let mut r = row(1, 1, "b", ticks, 13);
            r.details = None;
            r.memory = None;
            log.observe(&snap(
                start + Duration::from_secs(i),
                vec![r, row(9, 0, "unknown", 0, 1)],
            ));
        }
        assert_eq!(log.unknown, 1);
        let e = &log.entries[0];
        assert_eq!(
            (e.time(), e.peak, e.change()),
            ("0:00.001".into(), None, None)
        );
    }
    #[test]
    fn incomplete_member_prevents_partial_group_totals() {
        let mut log = Log::default();
        let now = Instant::now();
        let mut partial = row(2, 2, "a", 0, 10);
        partial.details = None;
        partial.memory = None;
        log.observe(&snap(now, vec![partial, row(3, 3, "a", 0, 5)]));
        assert_eq!((log.entries[0].private, log.entries[0].peak), (None, None));
        log.observe(&snap(
            now + Duration::from_secs(1),
            vec![row(3, 3, "a", 2, 7)],
        ));
        assert_eq!(log.entries[0].change(), None);
        assert_eq!(log.entries[0].peak, Some(7));
    }
    #[test]
    #[ignore]
    fn profile_app_history() {
        let start = Instant::now();
        for n in [500, 1000, 5000] {
            let mut s = snap(
                start,
                (0..n)
                    .map(|i| row(i + 10, 1, &format!("group{}.exe", i % 150), 10, 1024))
                    .collect(),
            );
            let mut log = Log::default();
            log.observe(&s);
            let mut samples = [0.; 7];
            for time in &mut samples {
                let begin = Instant::now();
                for _ in 0..200 {
                    s.at += Duration::from_secs(1);
                    log.observe(std::hint::black_box(&s));
                }
                *time = begin.elapsed().as_secs_f64() * 1e6 / 200.;
            }
            samples.sort_by(f64::total_cmp);
            eprintln!(
                "{n} rows / 150 names, {:.2} us per history update",
                samples[3]
            );
        }
    }
    #[test]
    fn bounds_names_and_keeps_tracking_known_apps() {
        let mut log = Log::default();
        let now = Instant::now();
        log.observe(&snap(
            now,
            (0..=LIMIT)
                .map(|i| row(i as u32 + 10, 1, &format!("a{i}"), 1, 1))
                .collect(),
        ));
        assert!(log.limited);
        assert_eq!(log.entries.len(), LIMIT);
        log.observe(&snap(
            now + Duration::from_secs(1),
            vec![row(10, 1, "a0", 12, 5)],
        ));
        assert_eq!(log.entries[0].cpu, 11);
    }
}
