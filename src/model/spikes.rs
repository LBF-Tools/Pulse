//! A bounded record of the busiest processes in each full sample.
use super::{Key, Row, Snapshot};
use std::{
    collections::VecDeque,
    time::{Duration, Instant},
};

pub const LIMIT: usize = 5;
pub struct Entry {
    pub key: Key,
    pub name: String,
    pub cpu: f64,
    pub memory: Option<u64>,
}

pub struct Frame {
    pub at: Instant,
    pub interval: Option<Duration>,
    pub top: Vec<Entry>,
}

#[derive(Default)]
pub struct Log(VecDeque<Frame>);

impl Log {
    pub fn clear(&mut self) {
        self.0.clear();
    }
    pub fn record(&mut self, s: &Snapshot, interval: Option<Duration>) {
        self.expire(s.at);
        // Keep five references on the stack. Don't sort or clone the full list.
        let mut winners: [Option<(&Row, f64)>; LIMIT] = [None; LIMIT];
        if interval.is_some() {
            for row in &s.rows {
                let Some(cpu) = row.cpu else {
                    continue;
                };
                if row.key.born == 0 || !(cpu > 0. && cpu <= 100.) {
                    continue;
                }
                let wins = |slot: &Option<(&Row, f64)>| {
                    slot.is_none_or(|(other, v)| cpu > v || (cpu == v && row.key < other.key))
                };
                if !wins(&winners[LIMIT - 1]) {
                    continue;
                }
                let i = winners.iter().position(wins).unwrap();
                winners[i..].rotate_right(1);
                winners[i] = Some((row, cpu));
            }
        }
        let mut top = Vec::with_capacity(LIMIT);
        for (row, cpu) in winners.into_iter().flatten() {
            top.push(Entry {
                key: row.key,
                name: row.name[..row.name.floor_char_boundary(256)].to_owned(),
                cpu,
                memory: row.memory,
            });
        }
        if self.0.len() == 420 {
            self.0.pop_front();
        }
        self.0.push_back(Frame {
            at: s.at,
            interval,
            top,
        });
    }
    fn expire(&mut self, now: Instant) {
        while self
            .0
            .front()
            .is_some_and(|f| now.saturating_duration_since(f.at) > Duration::from_secs(60))
        {
            self.0.pop_front();
        }
    }
    // A one-second system probe between full scans has no matching process rows.
    pub fn get(&self, at: Instant) -> Option<&Frame> {
        self.0
            .binary_search_by_key(&at, |f| f.at)
            .ok()
            .map(|idx| &self.0[idx])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn snapshot(at: Instant) -> Snapshot {
        Snapshot {
            rows: vec![],
            cpu: Some(50.),
            ram: None,
            at,
            fallback: false,
        }
    }
    fn row(pid: u32, cpu: f64) -> Row {
        Row {
            key: Key { pid, born: 5 },
            name: format!("app{pid}"),
            cpu: Some(cpu),
            ..Default::default()
        }
    }
    #[test]
    fn keeps_only_valid_top_five_with_deterministic_ties() {
        let mut log = Log::default();
        let now = Instant::now();
        let mut s = snapshot(now);
        s.rows = vec![
            row(10, 0.),
            row(2, 1.),
            row(18, 9.),
            row(14, 8.),
            row(7, 3.),
            row(9, 8.),
            row(23, 5.),
            row(3, 8.),
            row(12, f64::NAN),
            row(13, 101.),
            row(16, 90.),
        ];
        s.rows.last_mut().unwrap().key.born = 0;
        log.record(&s, Some(Duration::from_secs(5)));
        s.rows.clear();
        let f = log.get(now).unwrap();
        assert_eq!(
            f.top.iter().map(|e| e.key.pid).collect::<Vec<_>>(),
            [18, 3, 9, 14, 23]
        );
        assert_eq!(f.top[0].name, "app18");
        assert_eq!(f.interval, Some(Duration::from_secs(5)));
    }
    #[test]
    fn identity_survives_exit_and_reuse_without_assigning_probes_to_a_scan() {
        let start = Instant::now();
        let mut log = Log::default();
        let mut s = snapshot(start);
        s.rows.push(row(10, 17.));
        log.record(&s, Some(Duration::from_secs(1)));
        s.at += Duration::from_secs(5);
        s.rows[0].key.born = 9;
        log.record(&s, Some(Duration::from_secs(5)));
        assert_eq!(log.get(start).unwrap().top[0].key.born, 5);
        assert!(log.get(start + Duration::from_secs(1)).is_none());
        assert_eq!(log.get(s.at).unwrap().top[0].key.born, 9);
        s.at = start + Duration::from_secs(61);
        log.record(&s, None);
        assert!(log.get(start).is_none());
        assert!(log.get(s.at).unwrap().top.is_empty());
        log.clear();
        assert!(log.get(s.at).is_none());
    }
}
