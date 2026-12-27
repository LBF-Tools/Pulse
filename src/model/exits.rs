//! Observed disappearances, kept separate from every live action target.
#[cfg(test)]
mod tests;
use super::{compare, FilterKind, Key, Query, Row, Snapshot};
use std::{
    collections::{HashMap, VecDeque},
    time::{Duration, Instant},
};

const CAP: usize = 256;
const WINDOW: Duration = Duration::from_secs(60);
pub struct Exit {
    pub row: Row,
    pub seen: Instant,
}

impl Exit {
    pub fn label(&self, col: usize, now: Instant) -> String {
        match col {
            0 if self.row.pinned => format!("★  {}", self.row.name),
            2 => format!(
                "{} s ago",
                now.saturating_duration_since(self.seen).as_secs()
            ),
            4 => self.row.label(2),
            _ => self.row.label(col),
        }
    }
}

#[derive(Default)]
pub struct ExitLog {
    entries: VecDeque<Exit>,
    current: HashMap<u32, u64>,
}

impl ExitLog {
    pub fn len(&self) -> usize {
        self.entries.len()
    }
    pub fn clear(&mut self) {
        self.entries.clear();
        self.current.clear();
    }
    pub fn expire(&mut self, now: Instant) -> bool {
        let before = self.len();
        while self
            .entries
            .front()
            .is_some_and(|e| now.saturating_duration_since(e.seen) >= WINDOW)
        {
            self.entries.pop_front();
        }
        before != self.len()
    }
    // Return whether a displayed projection needs to be rebuilt.
    pub fn observe(&mut self, previous: Option<&Snapshot>, next: &Snapshot) -> bool {
        let before = self.len();
        self.expire(next.at);
        // Never infer an exit across a pause, failed scan, provider switch or long gap.
        let Some(old) = previous.filter(|old| {
            !old.fallback
                && !next.fallback
                && next.at.saturating_duration_since(old.at) < Duration::from_secs(8)
        }) else {
            self.clear();
            return before != 0;
        };
        // Most samples have identical membership and ordering. The common path
        // needs no allocation, sorting, process handles or extra Windows queries.
        if old
            .rows
            .iter()
            .map(|r| r.key)
            .eq(next.rows.iter().map(|r| r.key))
        {
            return before != self.len();
        }
        self.current.clear();
        self.current
            .extend(next.rows.iter().map(|r| (r.key.pid, r.key.born)));
        // A reappearing instance invalidates a prior inference. An unknown
        // creation time cannot establish that the PID has changed hands.
        let absent = |key: Key| match self.current.get(&key.pid) {
            None => true,
            Some(&born) => born != 0 && born != key.born,
        };
        self.entries.retain(|e| absent(e.row.key));
        let mut changed = self.len() != before;
        for row in &old.rows {
            if row.key.born == 0 || !absent(row.key) {
                continue;
            }
            changed = true;
            if self.entries.len() == CAP {
                self.entries.pop_front();
            }
            self.entries.push_back(Exit {
                row: row.clone(),
                seen: old.at,
            });
        }
        changed
    }
}

pub struct ExitList {
    pub filter: String,
    pub filter_kind: FilterKind,
    pub sort: usize,
    pub desc: bool,
    order: Vec<usize>,
}
impl Default for ExitList {
    fn default() -> Self {
        Self {
            filter: String::new(),
            filter_kind: FilterKind::Standard,
            sort: 2,
            desc: true,
            order: vec![],
        }
    }
}
impl ExitList {
    pub fn len(&self) -> usize {
        self.order.len()
    }
    pub fn get<'a>(&self, log: &'a ExitLog, pos: usize) -> Option<&'a Exit> {
        log.entries.get(*self.order.get(pos)?)
    }
    pub fn find(&self, log: &ExitLog, key: Key) -> Option<usize> {
        self.order
            .iter()
            .position(|&i| log.entries[i].row.key == key)
    }
    pub fn rebuild(&mut self, log: &ExitLog) {
        let query = Query::parse(&self.filter);
        self.filter_kind = query.kind();
        self.order.clear();
        // The exit log predates or outlives a live comparison and has no baseline.
        if self.filter_kind != FilterKind::Standard {
            return;
        }
        self.order.extend(
            log.entries
                .iter()
                .enumerate()
                .filter_map(|(i, e)| query.matches(&e.row).then_some(i)),
        );
        self.order.sort_unstable_by(|&i, &j| {
            let (x, y) = (&log.entries[i], &log.entries[j]);
            let (a, b) = (&x.row, &y.row);
            match self.sort {
                0 => compare(Some(&a.search), Some(&b.search), self.desc),
                1 => compare(Some(a.key.pid), Some(b.key.pid), self.desc),
                2 => compare(Some(x.seen), Some(y.seen), self.desc),
                3 => compare(a.memory, b.memory, self.desc),
                4 => compare(a.cpu, b.cpu, self.desc),
                _ => compare(a.peak, b.peak, self.desc),
            }
            .then(a.key.cmp(&b.key))
        });
    }
}
