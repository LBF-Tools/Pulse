//! A fixed, opt-in baseline for comparing the same live process across samples.
use super::{Key, Row, Snapshot, View};
use std::collections::HashMap;

pub const RAM_CHANGE: usize = 13;
pub const PRIVATE_CHANGE: usize = 14;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Change {
    Missing,
    New,
    Bytes(i64),
}

impl Change {
    pub fn bytes(self) -> Option<i64> {
        match self {
            Self::Bytes(n) => Some(n),
            _ => None,
        }
    }

    // Use whole KiB for small allocations. For larger readings the table
    // displays tenths of a MiB, while sorting keeps the original byte count.
    fn display(n: i64) -> (i64, &'static str) {
        match n.unsigned_abs() {
            0 => (0, "MiB"),
            1..1024 => (n, "B"),
            1024..1048576 => (n / 1024, "KiB"),
            _ => ((n as f64 * 10. / 1048576.).round() as i64, "MiB"),
        }
    }

    pub fn label(self) -> String {
        match self {
            Self::Missing => "—".into(),
            Self::New => "New".into(),
            Self::Bytes(0) => "0 MiB".into(),
            Self::Bytes(n) => match Self::display(n) {
                (v, "MiB") => format!("{:+}.{} MiB", v / 10, v.unsigned_abs() % 10),
                (v, unit) => format!("{v:+} {unit}"),
            },
        }
    }

    pub fn paint_key(self) -> Option<u64> {
        match self {
            Self::Missing => None,
            Self::New => Some(3),
            Self::Bytes(n) => {
                let (v, unit) = Self::display(n);
                let tag = match unit {
                    "B" => 0,
                    "KiB" => 1,
                    _ => 2,
                };
                Some(((v as u64) << 2) | tag)
            }
        }
    }
}

type Reading = [Option<u64>; 2];

fn readings(r: &Row) -> Reading {
    [r.memory, r.details.map(|d| d.private_bytes)]
}

pub(super) struct Comparison {
    baseline: HashMap<Key, Reading>,
    changes: Vec<[Change; 2]>,
    time: String,
}

impl Comparison {
    fn capture(snapshot: &Snapshot) -> Self {
        let baseline = snapshot
            .rows
            .iter()
            .filter(|r| r.key.born != 0)
            .map(|r| (r.key, readings(r)))
            .collect();
        Self {
            baseline,
            changes: Vec::new(),
            time: crate::timing::sample_time(snapshot.at),
        }
    }

    pub(super) fn changes_at(&self, index: usize) -> Option<&[Change; 2]> {
        self.changes.get(index)
    }

    pub(super) fn change_at(&self, index: usize, column: usize) -> Change {
        // Group rows are synthetic and have no corresponding process at capture.
        self.changes_at(index)
            .map_or(Change::Missing, |pair| pair[column - RAM_CHANGE])
    }

    // Align changes with the current snapshot before sorting. Sort comparisons
    // and paints never need to look up the process in the baseline again.
    pub(super) fn project(&mut self, rows: &[Row]) {
        self.changes.clear();
        self.changes.extend(rows.iter().map(|r| {
            if r.key.born == 0 {
                return [Change::Missing; 2];
            }
            let Some(before) = self.baseline.get(&r.key) else {
                return [Change::New; 2];
            };
            let now = readings(r);
            std::array::from_fn(|i| {
                now[i]
                    .zip(before[i])
                    .and_then(|(a, b)| i64::try_from(i128::from(a) - i128::from(b)).ok())
                    .map_or(Change::Missing, Change::Bytes)
            })
        }));
    }
}

impl View {
    pub fn reset_baseline(&mut self) {
        self.comparison = self.snap.as_ref().map(|s| Box::new(Comparison::capture(s)));
    }

    pub fn stop_comparing(&mut self) {
        self.comparison = None;
    }

    pub fn baseline_time(&self) -> Option<&str> {
        self.comparison.as_ref().map(|c| c.time.as_str())
    }

    pub fn memory_change(&self, position: usize, column: usize) -> Change {
        self.comparison
            .as_ref()
            .zip(self.order.get(position))
            .map_or(Change::Missing, |(c, &i)| c.change_at(i, column))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Details, Mode};
    use std::time::Instant;

    fn row(pid: u32, born: u64, ram: u64, private: u64) -> Row {
        Row {
            key: Key { pid, born },
            search: "worker.exe".into(),
            memory: Some(ram),
            details: Some(Details {
                private_bytes: private,
                handles: 1,
                session: 1,
            }),
            ..Default::default()
        }
    }

    fn view(rows: Vec<Row>) -> View {
        let mut v = View {
            snap: Some(Snapshot {
                rows,
                at: Instant::now(),
                cpu: None,
                ram: None,
                fallback: false,
            }),
            sort: PRIVATE_CHANGE,
            ..Default::default()
        };
        v.reset_baseline();
        v.rebuild();
        v
    }

    #[test]
    fn compare_both_readings_across_reorder_and_reused_pid() {
        let mut v = view(vec![
            row(10, 1, 100, 10),
            row(11, 2, 200, 20),
            row(12, 3, 300, 30),
        ]);
        assert_eq!(v.memory_change(0, RAM_CHANGE), Change::Bytes(0));
        v.snap.as_mut().unwrap().rows = vec![
            row(11, 2, 300, 12),
            row(10, 1, 60, 55),
            row(12, 4, 500, 40),
            row(13, 0, 10, 5),
        ];
        v.rebuild();
        assert_eq!(v.order, [1, 0, 2, 3]);
        assert_eq!(v.memory_change(0, RAM_CHANGE), Change::Bytes(-40));
        assert_eq!(v.memory_change(0, PRIVATE_CHANGE), Change::Bytes(45));
        assert_eq!(v.memory_change(1, PRIVATE_CHANGE), Change::Bytes(-8));
        assert_eq!(v.memory_change(2, PRIVATE_CHANGE), Change::New);
        assert_eq!(v.memory_change(3, RAM_CHANGE), Change::Missing);
        v.desc = false;
        v.rebuild();
        assert_eq!(v.order, [0, 1, 2, 3]);
        v.sort = RAM_CHANGE;
        v.rebuild();
        assert_eq!(v.order, [1, 0, 2, 3]);
        assert_eq!(v.comparison.as_ref().unwrap().baseline.len(), 3);
    }

    #[test]
    fn reset_includes_filtered_rows_and_missing_values_stay_unknown() {
        let mut a = row(1, 1, 88, 5);
        a.details = None;
        let mut v = view(vec![a, row(2, 2, 90, 7)]);
        v.snap.as_mut().unwrap().rows[0] = row(1, 1, 99, 15);
        v.snap.as_mut().unwrap().rows[1].memory = None;
        v.filter = "pid:1".into();
        v.rebuild();
        assert_eq!(v.label(0, PRIVATE_CHANGE), "—");
        assert_eq!(v.label(0, RAM_CHANGE), "+11 B");
        v.reset_baseline();
        v.filter.clear();
        v.rebuild();
        assert_eq!(v.label(0, PRIVATE_CHANGE), "0 MiB");
        assert_eq!(v.label(1, PRIVATE_CHANGE), "0 MiB");
        assert_eq!(v.label(1, RAM_CHANGE), "—");
        v.mode = Mode::Apps;
        v.rebuild();
        assert_eq!(v.label(0, PRIVATE_CHANGE), "—");
        v.toggle(0);
        assert_eq!(v.label(1, PRIVATE_CHANGE), "0 MiB");
        v.stop_comparing();
        assert!(v.baseline_time().is_none());
    }

    #[test]
    fn change_filters_keep_process_identity_across_modes_and_rebase() {
        for mode in [Mode::List, Mode::Tree, Mode::Apps] {
            let mut v = view(vec![row(10, 1, 1, 1), row(11, 2, 1024, 1)]);
            v.mode = mode;
            v.filter = "worker privatedelta>=10mib ramdelta<0".into();
            let mut child = row(11, 2, 512, 1 + (10 << 20));
            child.parent = 10;
            v.snap.as_mut().unwrap().rows = vec![child, row(10, 1, 1, 1)];
            v.rebuild();
            assert_eq!(v.matches, 1);
            let pos = v.first_match().unwrap();
            assert_eq!(pos, usize::from(mode != Mode::List));
            assert_eq!(v.row(pos).unwrap().key.pid, 11);
            assert_eq!(v.label(pos, PRIVATE_CHANGE), "+10.0 MiB");
            v.reset_baseline();
            v.rebuild();
            assert_eq!(v.matches, 0);
            assert!(v.order.is_empty());
            v.snap.as_mut().unwrap().rows[0].key.born = 3;
            v.filter = "is:new pid:11".into();
            v.rebuild();
            assert_eq!(v.matches, 1);
            assert_eq!(v.row(v.first_match().unwrap()).unwrap().key.born, 3);
            v.stop_comparing();
            v.rebuild();
            assert!(v.order.is_empty());
        }
    }

    #[test]
    fn delta_search_tracks_consecutive_samples_without_moving_the_baseline() {
        let mut v = view(vec![row(1, 1, 1024, 0)]);
        v.filter = "privatedelta>=1".into();
        for (n, count) in [(0, 0), (1 << 20, 1), (2 << 20, 1), (1, 0)] {
            v.snap.as_mut().unwrap().rows[0] = row(1, 1, 1024, n);
            v.rebuild();
            assert_eq!(v.matches, count);
        }
        v.filter = "ramdelta:0".into();
        v.refilter();
        assert_eq!(v.matches, 1);
        v.stop_comparing();
        v.rebuild();
        assert_eq!(v.matches, 0);
    }

    #[test]
    fn signed_labels_and_repaint_keys_agree() {
        use Change::*;
        let cases = [
            (Missing, "—"),
            (New, "New"),
            (Bytes(0), "0 MiB"),
            (Bytes(4), "+4 B"),
            (Bytes(4096), "+4 KiB"),
            (Bytes(-4096), "-4 KiB"),
            (Bytes(1 << 20), "+1.0 MiB"),
            (Bytes((1 << 20) + 4096), "+1.0 MiB"),
            (Bytes(-1572864), "-1.5 MiB"),
        ];
        for (c, label) in cases {
            assert_eq!(c.label(), label);
            for (other, text) in cases {
                assert_eq!(c.paint_key() == other.paint_key(), label == text);
            }
        }
    }
}
