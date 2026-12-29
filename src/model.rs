pub mod alerts;
pub mod apps;
#[cfg(test)]
mod benchmark;
pub mod exits;
mod filter;
mod hierarchy;
pub mod memory;
pub mod spikes;
use filter::Query;
pub use filter::{FileField, FilterKind};
pub(crate) use hierarchy::is_parent;
pub use hierarchy::{Identity, Mode};
use std::{
    cmp::Ordering,
    collections::{HashMap, HashSet, VecDeque},
    time::{Duration, Instant},
};

#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash, Default, Ord, PartialOrd)]
pub struct Key {
    pub pid: u32,
    pub born: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Details {
    pub handles: u32,
    pub session: u32,
    pub private_bytes: u64,
}

#[derive(Clone, Debug, Default)]
pub struct Row {
    pub key: Key,
    pub name: String,
    pub search: String,
    pub hung: bool,
    pub pinned: bool,
    pub parent: u32,
    pub threads: u32,
    pub age: Option<u32>,
    pub memory: Option<u64>,
    pub ticks: Option<u64>,
    // Transfer totals at collection, replaced by bytes per second before publication.
    pub io: Option<[u64; 2]>,
    pub details: Option<Details>,
    pub cpu: Option<f64>,
    pub peak: Option<f64>,
}

fn io_rate(old: [u64; 2], new: [u64; 2], elapsed: Duration) -> Option<[u64; 2]> {
    let bytes_per_second = |i: usize| {
        let delta = new[i].checked_sub(old[i])?;
        let ns = elapsed.as_nanos();
        u64::try_from((u128::from(delta) * 1_000_000_000 + ns / 2).checked_div(ns)?).ok()
    };
    Some([bytes_per_second(0)?, bytes_per_second(1)?])
}

pub(crate) fn rate_label(value: Option<u64>) -> String {
    let Some(bytes) = value else {
        return "—".into();
    };
    if bytes < 1024 {
        return format!("{bytes} B/s");
    }
    let mut v = bytes as f64 / 1024.;
    for unit in ["KiB", "MiB", "GiB", "TiB", "PiB", "EiB"] {
        if v < 1024. {
            return format!("{v:.1} {unit}/s");
        }
        v /= 1024.;
    }
    unreachable!()
}

impl Row {
    pub fn cpu_time(&self) -> String {
        let Some(ticks) = self.ticks else {
            return "—".into();
        };
        let tenths = ticks / 1_000_000;
        format!(
            "{:02}:{:02}:{:02}.{}",
            tenths / 36000,
            tenths / 600 % 60,
            tenths / 10 % 60,
            tenths % 10
        )
    }
    // Tenths of a percent or MiB, and whole threads. Sorting and history
    // use the original counters, never these presentation values.
    pub fn display_value(&self, col: usize) -> Option<u64> {
        let value = match col {
            2 => self.cpu?,
            3 => self.memory? as f64 / 1048576.,
            4 => return Some(self.threads.into()),
            5 => self.peak?,
            6 | 7 => return Some(self.io?[col - 6]),
            8 => return Some(self.details?.handles.into()),
            9 => self.details?.private_bytes as f64 / 1048576.,
            10 => return Some(self.ticks? / 1_000_000),
            11 => return (self.key.born != 0).then_some(self.key.born),
            12 => return Some(crate::timing::display_age(self.age?).into()),
            _ => return None,
        };
        Some((value * 10.).round_ties_even() as u64)
    }
    pub fn label(&self, col: usize) -> String {
        match col {
            0 => self.name.clone(),
            1 => self.key.pid.to_string(),
            6 | 7 => rate_label(self.display_value(col)),
            8 => self
                .display_value(col)
                .map_or_else(|| "—".into(), |v| v.to_string()),
            10 => self.cpu_time(),
            11 => self
                .display_value(11)
                .map_or_else(|| "—".into(), crate::timing::started),
            12 => self
                .age
                .map_or_else(|| "—".into(), crate::timing::age_label),
            2 | 3 | 5 | 9 => match self.display_value(col) {
                Some(v) => {
                    let unit = if matches!(col, 3 | 9) { " MiB" } else { "%" };
                    format!("{}.{}{unit}", v / 10, v % 10)
                }
                None => "—".into(),
            },
            _ => self.threads.to_string(),
        }
    }
    pub fn actionable(&self) -> bool {
        self.key.pid > 4 && self.key.pid != std::process::id() && self.key.born != 0
    }
}

pub struct Snapshot {
    pub rows: Vec<Row>,
    pub cpu: Option<f64>,
    pub ram: Option<(u64, u64)>,
    pub at: Instant,
    pub fallback: bool,
}
// Decreasing queue of candidate maxima. Discard smaller samples as they
// can never win while a newer, higher value is inside the same minute.
#[derive(Default)]
struct Activity {
    ticks: Option<u64>,
    io: Option<[u64; 2]>,
    seen: bool,
    peaks: VecDeque<(Instant, f64)>,
    last_zero: Option<Instant>,
}
impl Activity {
    fn update(&mut self, now: Instant, value: Option<f64>) -> Option<f64> {
        while self
            .peaks
            .front()
            .is_some_and(|(t, _)| now.saturating_duration_since(*t) >= Duration::from_secs(60))
        {
            self.peaks.pop_front();
        }
        // A zero can only win once every positive candidate has expired.
        // Store the newest zero inline so idle processes need no queue allocation.
        if value == Some(0.) {
            self.last_zero = Some(now);
        } else if let Some(value) = value {
            while self.peaks.back().is_some_and(|(_, v)| *v <= value) {
                self.peaks.pop_back();
            }
            self.peaks.push_back((now, value));
        }
        if let Some(&(_, peak)) = self.peaks.front() {
            return Some(peak);
        }
        if self.peaks.capacity() != 0 {
            self.peaks = VecDeque::new();
        }
        self.last_zero
            .filter(|t| now.saturating_duration_since(*t) < Duration::from_secs(60))
            .map(|_| 0.)
    }
}
#[derive(Default)]
pub struct Deltas {
    at: Option<Instant>,
    old: HashMap<Key, Activity>,
    system: Option<(u64, u64)>,
}
impl Deltas {
    pub fn clear_io(&mut self) {
        for v in self.old.values_mut() {
            v.io = None;
        }
    }
    pub fn update(
        &mut self,
        rows: &mut [Row],
        now: Instant,
        cores: u32,
        times: Option<(u64, u64)>,
    ) -> Option<f64> {
        let dt = self
            .at
            .replace(now)
            .map(|t| now.saturating_duration_since(t))
            .filter(|d| *d >= Duration::from_millis(50) && *d < Duration::from_secs(8));
        let previous = std::mem::replace(&mut self.system, times);
        let seconds = dt.map(|d| d.as_secs_f64());
        let cores = cores.max(1) as f64;
        self.old.reserve(rows.len().saturating_sub(self.old.len()));
        let wall_time = crate::timing::now();
        for row in rows {
            row.age = crate::timing::age_seconds(row.key.born, wall_time);
            row.cpu = None;
            row.peak = None;
            let transfers = row.io.take();
            if let Some(ticks) = row.ticks.filter(|_| row.key.born != 0) {
                let activity = self.old.entry(row.key).or_default();
                activity.seen = true;
                let prior = std::mem::replace(&mut activity.io, transfers);
                if let (Some(old), Some(new), Some(elapsed)) = (prior, transfers, dt) {
                    row.io = io_rate(old, new, elapsed);
                }
                let delta = activity
                    .ticks
                    .replace(ticks)
                    .and_then(|prior| ticks.checked_sub(prior));
                if let (Some(delta), Some(seconds)) = (delta, seconds) {
                    row.cpu = Some(if delta == 0 {
                        0.
                    } else {
                        (delta as f64 / 100_000. / seconds / cores).min(100.)
                    });
                }
                row.peak = activity.update(now, row.cpu);
            }
        }
        // Keep only this sample's verified processes. Missing ticks break
        // continuity even if the same PID and creation time return later.
        self.old
            .retain(|_, activity| std::mem::take(&mut activity.seen));
        dt?;
        busy_percent(previous?, times?)
    }
}
pub fn busy_percent((old_idle, old_total): (u64, u64), (idle, total): (u64, u64)) -> Option<f64> {
    let elapsed = total.checked_sub(old_total)?;
    let busy = elapsed.checked_sub(idle.checked_sub(old_idle)?)?;
    (elapsed != 0).then(|| 100.0 * busy as f64 / elapsed as f64)
}

// Search once around the visible projection, starting past the current row.
// The exit log has no context rows and can accept every visible position.
pub fn next_match(
    len: usize,
    current: Option<usize>,
    backwards: bool,
    matches: impl Fn(usize) -> bool,
) -> Option<usize> {
    let current = current.filter(|&i| i < len);
    if backwards {
        let start = current.unwrap_or(len);
        (0..start)
            .rev()
            .chain((start..len).rev())
            .find(|&i| matches(i))
    } else {
        let start = current.map_or(0, |i| i + 1);
        (start..len).chain(0..start).find(|&i| matches(i))
    }
}

pub struct View {
    pub limits: alerts::Limits,
    pub alert_count: usize,
    pub mode: Mode,
    hierarchy: hierarchy::Hierarchy,
    comparison: Option<Box<memory::Comparison>>,
    pub matches: usize,
    pub snap: Option<Snapshot>,
    pub order: Vec<usize>,
    sorted: Vec<usize>,
    pub filter: String,
    pub filter_kind: FilterKind,
    pub waiting_for_cpu: bool,
    file_field: Option<FileField>,
    file_text: HashMap<Key, String>,
    file_cursor: usize,
    pub sort: usize,
    pub desc: bool,
    pub frozen: bool,
    pins: HashSet<Key>,
    ranks: HashMap<Key, usize>,
    previous_filter: String,
}
impl Default for View {
    fn default() -> Self {
        Self {
            limits: Default::default(),
            alert_count: 0,
            mode: Mode::List,
            hierarchy: Default::default(),
            comparison: None,
            matches: 0,
            snap: None,
            order: vec![],
            sorted: vec![],
            filter: String::new(),
            filter_kind: FilterKind::Standard,
            waiting_for_cpu: false,
            file_field: None,
            file_text: HashMap::new(),
            file_cursor: 0,
            sort: 3,
            desc: true,
            frozen: false,
            pins: HashSet::new(),
            ranks: HashMap::new(),
            previous_filter: String::new(),
        }
    }
}
fn compare<T: PartialOrd>(a: Option<T>, b: Option<T>, desc: bool) -> Ordering {
    match (a, b) {
        (Some(a), Some(b)) => if desc {
            b.partial_cmp(&a)
        } else {
            a.partial_cmp(&b)
        }
        .unwrap_or(Ordering::Equal),
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        _ => Ordering::Equal,
    }
}
// Match the decimal spelling, including interior zeros, without allocating
// a String for every process on each numeric keystroke.
fn pid_contains(mut pid: u32, digits: &[u8]) -> bool {
    let mut buf = [0; 10];
    let mut pos = buf.len();
    loop {
        pos -= 1;
        buf[pos] = b'0' + (pid % 10) as u8;
        pid /= 10;
        if pid == 0 {
            break;
        }
    }
    buf[pos..].windows(digits.len()).any(|part| part == digits)
}

impl View {
    pub fn row(&self, i: usize) -> Option<&Row> {
        self.snap.as_ref()?.rows.get(*self.order.get(i)?)
    }
    pub fn locate(&self, key: Key) -> Option<usize> {
        let rows = &self.snap.as_ref()?.rows;
        self.order
            .iter()
            .position(|&i| rows.get(i).is_some_and(|r| r.key == key))
    }
    pub fn pin_count(&self) -> usize {
        self.pins.len()
    }

    // Only real rows with a known creation time can be tracked across scans.
    pub fn toggle_pin(&mut self, pos: usize) -> Option<bool> {
        let index = *self.order.get(pos)?;
        let row = self.snap.as_mut()?.rows.get_mut(index)?;
        if row.key.born == 0 {
            return None;
        }
        row.pinned = if self.pins.remove(&row.key) {
            false
        } else {
            self.pins.insert(row.key)
        };
        Some(row.pinned)
    }

    pub fn apply_pins(&mut self, rows: &mut [Row]) {
        if self.pins.is_empty() {
            return;
        }
        let mut found = 0;
        for row in rows.iter_mut() {
            row.pinned = self.pins.contains(&row.key);
            found += usize::from(row.pinned);
        }
        if found != self.pins.len() {
            self.pins.clear();
            self.pins
                .extend(rows.iter().filter(|r| r.pinned).map(|r| r.key));
        }
    }

    pub fn rebuild(&mut self) {
        self.order.clear();
        self.previous_filter.clear();
        let Some(snap) = &self.snap else { return };
        let rows = &snap.rows;
        if let Some(c) = self.comparison.as_mut() {
            c.project(rows);
        }
        let comparison = self.comparison.as_deref();
        self.hierarchy.build(self.mode, rows);
        let groups = &self.hierarchy.groups;
        let display = |i: usize| {
            if i < rows.len() {
                &rows[i]
            } else {
                &groups[i - rows.len()]
            }
        };
        let compare_rows = |&i: &usize, &j: &usize| {
            let (a, b) = (display(i), display(j));
            match self.sort {
                0 => compare(Some(&a.search), Some(&b.search), self.desc),
                1 => compare(
                    (a.key.pid != 0).then_some(a.key.pid),
                    (b.key.pid != 0).then_some(b.key.pid),
                    self.desc,
                ),
                2 => compare(a.cpu, b.cpu, self.desc),
                3 => compare(a.memory, b.memory, self.desc),
                5 => compare(a.peak, b.peak, self.desc),
                6..=8 => compare(
                    a.display_value(self.sort),
                    b.display_value(self.sort),
                    self.desc,
                ),
                9 => compare(
                    a.details.map(|d| d.private_bytes),
                    b.details.map(|d| d.private_bytes),
                    self.desc,
                ),
                10 => compare(a.ticks, b.ticks, self.desc),
                11 => compare(a.display_value(11), b.display_value(11), self.desc),
                // Creation timestamps preserve ordering for processes born within the same second.
                12 => compare(
                    a.age.map(|_| a.key.born),
                    b.age.map(|_| b.key.born),
                    !self.desc,
                ),
                memory::RAM_CHANGE | memory::PRIVATE_CHANGE => {
                    let change =
                        |index| comparison.and_then(|c| c.change_at(index, self.sort).bytes());
                    compare(change(i), change(j), self.desc)
                }
                _ => compare(Some(a.threads), Some(b.threads), self.desc),
            }
            .then(a.key.cmp(&b.key))
            .then_with(|| a.search.cmp(&b.search))
        };
        checkpoint!("sort_start");
        let indices = 0..rows.len() + groups.len();
        if self.frozen {
            // The previous preorder assigned dense ranks, even to hidden rows.
            // Leave holes for exits and append newcomers in the active sort order.
            self.sorted.clear();
            let slots = self.ranks.len() + self.hierarchy.group_ranks.len();
            self.sorted.resize(slots, usize::MAX);
            for i in indices {
                let rank = if i < rows.len() {
                    self.ranks.get(&rows[i].key)
                } else {
                    self.hierarchy
                        .group_ranks
                        .get(&groups[i - rows.len()].search)
                };
                if let Some(&r) = rank.filter(|&&r| r < slots && self.sorted[r] == usize::MAX) {
                    self.sorted[r] = i;
                } else {
                    self.sorted.push(i);
                }
            }
            self.sorted[slots..].sort_unstable_by(compare_rows);
            self.sorted.retain(|&i| i != usize::MAX);
        } else if self.mode == Mode::List && self.sorted.len() == rows.len() {
            // sorted is always a permutation of all indices, even after filtering.
            // Revalidate against this snapshot, never reuse identities or metrics.
            // Limit shifts to a linear budget when Windows has renumbered rows.
            let mut budget = rows.len() / 4 + 8;
            for i in 1..self.sorted.len() {
                let current = self.sorted[i];
                if compare_rows(&self.sorted[i - 1], &current) != Ordering::Greater {
                    continue;
                }
                let pos = self.sorted[..i - 1]
                    .partition_point(|prev| compare_rows(prev, &current) != Ordering::Greater);
                let Some(left) = budget.checked_sub(i - pos) else {
                    self.sorted.clear();
                    self.sorted.extend(indices);
                    self.sorted.sort_unstable_by(compare_rows);
                    break;
                };
                budget = left;
                self.sorted.copy_within(pos..i, pos + 1);
                self.sorted[pos] = current;
            }
        } else {
            self.sorted.clear();
            self.sorted.extend(indices);
            self.sorted.sort_unstable_by(compare_rows);
        }
        self.hierarchy.preorder(&mut self.sorted);
        if self.frozen {
            self.remember_order();
        }
        // Keep tree ancestry and app grouping intact. Partition only after
        // capturing frozen ranks so unpinning can restore the original order.
        if self.mode == Mode::List && !self.pins.is_empty() {
            let rows = &self.snap.as_ref().unwrap().rows;
            self.sorted.sort_by_key(|&i| !rows[i].pinned);
        }
        checkpoint!("sorted");
        self.refilter();
    }
    pub fn set_frozen(&mut self, freeze: bool) {
        if freeze && !self.frozen {
            self.remember_order();
        }
        self.frozen = freeze;
    }
    fn remember_order(&mut self) {
        self.ranks.clear();
        self.hierarchy.group_ranks.clear();
        let Some(snap) = &self.snap else { return };
        let rows = &snap.rows;
        for (rank, &i) in self.sorted.iter().enumerate() {
            if let Some(row) = rows.get(i) {
                self.ranks.insert(row.key, rank);
            } else {
                self.hierarchy
                    .group_ranks
                    .insert(self.hierarchy.groups[i - rows.len()].search.clone(), rank);
            }
        }
    }
    // The global count is independent of searches, groups and collapsed branches.
    pub fn update_alerts(&mut self) {
        self.alert_count = self.snap.as_ref().map_or(0, |s| self.limits.count(&s.rows));
    }
    // Only the active search field is indexed. Use the complete snapshot so
    // collapsed or initially hidden processes can also become matches.
    pub fn file_batch(&mut self) -> Option<(FileField, Vec<Key>)> {
        let field = self.file_field?;
        let rows = &self.snap.as_ref()?.rows;
        // Only skip confirmed results. A paused or interrupted request may
        // never reply, so retry its first unresolved row when we resume.
        let mut missing = rows
            .get(self.file_cursor..)?
            .iter()
            .enumerate()
            .filter(|(_, row)| row.key.born != 0 && !self.file_text.contains_key(&row.key));
        let Some((offset, first)) = missing.next() else {
            self.file_cursor = rows.len();
            return None;
        };
        self.file_cursor += offset;
        let mut batch = Vec::with_capacity(32);
        batch.push(first.key);
        batch.extend(missing.take(31).map(|(_, row)| row.key));
        Some((field, batch))
    }

    pub fn accept_files(&mut self, field: FileField, results: Vec<(Key, String)>) -> bool {
        if self.file_field != Some(field) {
            return false;
        }
        let Some((_, needle)) = FileField::parse(&self.filter) else {
            return false;
        };
        let hit = results.iter().any(|(_, value)| value.contains(needle));
        self.file_text.extend(results);
        hit
    }

    // Returns true only if the visible rows and match badge are known to be unchanged.
    pub fn refilter(&mut self) -> bool {
        let Some(snap) = &self.snap else {
            self.order.clear();
            self.previous_filter.clear();
            self.matches = 0;
            return false;
        };
        let query = Query::parse(&self.filter);
        self.filter_kind = query.kind();
        // A system graph probe cannot make per-process CPU values available.
        self.waiting_for_cpu = self.filter_kind == FilterKind::Standard
            && query.uses_cpu()
            && !snap.rows.iter().any(|row| row.cpu.is_some());
        let file_field = match query {
            Query::File(field, text) if !text.is_empty() => Some(field),
            _ => None,
        };
        if file_field != self.file_field {
            self.file_field = file_field;
            self.file_text = HashMap::new();
        }
        if self.file_text.len() > snap.rows.len() + 128 {
            let live: HashSet<_> = snap.rows.iter().map(|r| r.key).collect();
            self.file_text.retain(|key, _| live.contains(key));
        }
        // Changes are indexed by snapshot position, never by the sorted or filtered
        // row number. Ordinary searches do not touch the comparison buffer.
        let comparison = self
            .comparison
            .as_deref()
            .filter(|_| self.filter_kind == FilterKind::Comparison);
        // Both projections test all rows, even in collapsed branches. Record
        // the first gap in snapshot order here to avoid a second cache pass.
        self.file_cursor = snap.rows.len();
        let mut matches = |i: usize| {
            snap.rows.get(i).is_some_and(|r| {
                if let Query::File(_, needle) = query {
                    if let Some(value) = self.file_text.get(&r.key) {
                        return value.contains(needle);
                    }
                    if r.key.born != 0 {
                        self.file_cursor = self.file_cursor.min(i);
                    }
                    return false;
                }
                query.matches_in(r, comparison.and_then(|c| c.changes_at(i)), self.limits)
            })
        };
        if self.mode == Mode::List {
            // Dispatch once per search, keeping the per-row substring path small.
            // Extending an exact PID or threshold can introduce new matches.
            let Query::Plain(text, digits) = query else {
                self.previous_filter.clear();
                self.order.clear();
                if matches!(self.filter_kind, FilterKind::Standard | FilterKind::File)
                    || comparison.is_some()
                {
                    self.order
                        .extend(self.sorted.iter().copied().filter(|&i| matches(i)));
                }
                self.matches = self.order.len();
                return false;
            };
            let hit = |i: usize| filter::plain_match(&snap.rows[i], text, digits);
            let narrowing =
                !self.previous_filter.is_empty() && text.starts_with(&self.previous_filter);
            if narrowing {
                self.order.retain(|&i| hit(i));
            } else {
                self.order.clear();
                if text.is_empty() {
                    self.order.extend_from_slice(&self.sorted);
                } else {
                    self.order
                        .extend(self.sorted.iter().copied().filter(|&i| hit(i)));
                }
            }
            self.previous_filter.clone_from(&self.filter);
            let unchanged = narrowing && self.matches == self.order.len();
            self.matches = self.order.len();
            unchanged
        } else {
            self.order.clear();
            self.matches = self.hierarchy.project(
                &snap.rows,
                &self.sorted,
                &mut self.order,
                &self.filter,
                matches,
            );
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cpu_waiting_message_only_applies_to_valid_cpu_filters() {
        for query in ["cpu>1%", "pid:123 cpu>0%", "example peak>=2"] {
            assert!(Query::parse(query).uses_cpu(), "{query}");
        }
        for query in ["", "cpu.exe", "name:cpu.exe", "cpu>", "ram>100", "is:hung"] {
            assert!(!Query::parse(query).uses_cpu(), "{query}");
        }
        let mut v = View {
            filter: "cpu>2%".into(),
            snap: Some(Snapshot {
                at: Instant::now(),
                rows: vec![Row::default()],
                cpu: None,
                ram: None,
                fallback: false,
            }),
            ..Default::default()
        };
        v.rebuild();
        assert!(v.waiting_for_cpu && v.order.is_empty());
        v.snap.as_mut().unwrap().rows[0].cpu = Some(0.);
        v.rebuild();
        assert!(!v.waiting_for_cpu && v.order.is_empty());
    }

    #[test]
    fn incremental_list_order_matches_fresh_sort_after_churn() {
        let rows = (0..257u32)
            .map(|i| Row {
                key: Key {
                    pid: i + 1,
                    born: i as u64 + 1,
                },
                parent: i,
                search: format!("worker{}.exe", i % 7),
                memory: (!i.is_multiple_of(9)).then_some((i % 31) as u64),
                cpu: (!i.is_multiple_of(8)).then_some((i % 13) as f64),
                threads: i % 17,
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
        for step in 0..180 {
            v.sort = [3, 2, 1, 0, 4][step / 12 % 5];
            v.desc = step % 24 < 12;
            let rows = &mut v.snap.as_mut().unwrap().rows;
            match step % 12 {
                1 => rows[5].memory = Some(17),
                2 => rows.rotate_right(1),
                3 => rows.reverse(),
                4 => rows[42].key.born += 1,
                5 => {
                    rows.remove(7);
                }
                6 => rows.push(Row {
                    key: Key {
                        pid: 1000 + step as u32,
                        born: 17,
                    },
                    ..Default::default()
                }),
                7 => v.filter = "worker3".into(),
                8 => v.filter.clear(),
                9 => {
                    v.toggle_pin(0);
                }
                10 => {
                    v.mode = Mode::Tree;
                    v.rebuild();
                    v.mode = Mode::List;
                }
                11 => {
                    v.set_frozen(true);
                    v.rebuild();
                    v.set_frozen(false);
                }
                _ => {}
            }
            v.rebuild();
            let fast = v.order.clone();
            let all = v.sorted.clone();
            v.sorted.clear();
            v.rebuild();
            assert_eq!(fast, v.order, "visible order at {step}");
            assert_eq!(all, v.sorted, "full order at {step}");
        }
    }

    #[test]
    fn cpu_time_keeps_days_and_distinguishes_missing_from_zero() {
        let mut r = Row::default();
        assert_eq!(r.cpu_time(), "—");
        r.ticks = Some(0);
        assert_eq!(r.cpu_time(), "00:00:00.0");
        r.ticks = Some(900619999999);
        assert_eq!(r.cpu_time(), "25:01:01.9");
    }
    #[test]
    fn numeric_labels_and_repaint_values_share_precision() {
        let mut row = Row::default();
        for col in [2, 3, 5] {
            assert_eq!(row.display_value(col), None);
            assert_eq!(row.label(col), "—");
        }
        row.cpu = Some(0.049);
        row.memory = Some(3 * 1048576 + 52429);
        row.threads = 42;
        row.peak = Some(99.96);
        assert_eq!(row.display_value(2), Some(0));
        assert_eq!(row.label(2), "0.0%");
        assert_eq!(row.display_value(3), Some(31));
        assert_eq!(row.label(3), "3.1 MiB");
        assert_eq!(row.display_value(4), Some(42));
        assert_eq!(row.label(4), "42");
        assert_eq!(row.label(5), "100.0%");
        row.memory = Some(3 * 1048576 + 52428);
        assert_eq!(row.display_value(3), Some(30));
        assert_eq!(row.label(3), "3.0 MiB");
        row.cpu = Some(0.25);
        assert_eq!(row.label(2), "0.2%");
        assert_eq!(row.cpu, Some(0.25));
    }
    fn sample(pid: u32, born: u64, ticks: u64) -> Row {
        Row {
            key: Key { pid, born },
            ticks: Some(ticks),
            search: "sample.exe".into(),
            ..Default::default()
        }
    }
    #[test]
    fn io_needs_consecutive_valid_samples_for_the_same_process() {
        let mut d = Deltas::default();
        let t = Instant::now();
        let mut read = |ms, born, io| {
            let mut rows = [sample(9, born, 1)];
            rows[0].io = io;
            d.update(&mut rows, t + Duration::from_millis(ms), 4, None);
            rows[0].io
        };
        assert_eq!(read(0, 1, Some([4, 3])), None);
        assert_eq!(read(250, 1, Some([260, 3])), Some([1024, 0]));
        assert_eq!(read(5250, 1, Some([265, 13])), Some([1, 2]));
        assert_eq!(read(6250, 1, Some([2, 14])), None);
        assert_eq!(read(7250, 2, Some([2048, 1024])), None);
        assert_eq!(read(8250, 2, None), None);
        assert_eq!(read(9250, 2, Some([4096, 1024])), None);
        assert_eq!(read(17250, 2, Some([8192, 4096])), None);
        assert_eq!(read(18250, 2, Some([8192, 4096])), Some([0, 0]));
        assert_eq!(read(19250, 0, Some([8192, 4096])), None);
    }
    #[test]
    fn deltas_reset_on_reuse_and_sleep() {
        let mut d = Deltas::default();
        let t = Instant::now();
        let mut r = [sample(9, 1, 0)];
        assert_eq!(d.update(&mut r, t, 4, Some((0, 0))), None);
        r[0].ticks = Some(10_000_000);
        assert_eq!(
            d.update(&mut r, t + Duration::from_secs(1), 4, Some((300, 400))),
            Some(25.0)
        );
        assert_eq!(r[0].cpu, Some(25.0));
        r[0] = sample(9, 2, 50_000_000);
        d.update(&mut r, t + Duration::from_secs(2), 4, None);
        assert_eq!(r[0].cpu, None);
        d.update(&mut r, t + Duration::from_secs(10), 4, None);
        assert_eq!(r[0].cpu, None);
    }
    #[test]
    fn missing_process_or_missing_ticks_breaks_continuity() {
        let t = Instant::now();
        let mut d = Deltas::default();
        let mut rows = [sample(10, 1, 1000), sample(12, 2, 2000)];
        d.update(&mut rows, t, 1, None);
        rows[0].ticks = None;
        d.update(&mut rows[..1], t + Duration::from_secs(1), 1, None);
        assert!(d.old.is_empty());
        rows[0].ticks = Some(3000);
        d.update(&mut rows, t + Duration::from_secs(2), 1, None);
        assert!(rows.iter().all(|r| r.cpu.is_none() && r.peak.is_none()));
    }
    #[test]
    fn freeze_survives_filter_and_reuse() {
        let mut v = View {
            sort: 1,
            desc: false,
            snap: Some(Snapshot {
                rows: vec![sample(11, 1, 0), sample(12, 2, 0)],
                cpu: None,
                ram: None,
                at: Instant::now(),
                fallback: false,
            }),
            ..Default::default()
        };
        v.rebuild();
        let old = v.row(0).unwrap().key;
        v.set_frozen(true);
        v.filter = "12".into();
        v.rebuild();
        assert_eq!(v.order, [1]);
        v.filter.clear();
        v.snap.as_mut().unwrap().rows[0].key.born = 99;
        v.rebuild();
        assert_eq!(v.locate(old), None);
        assert_eq!(v.order, [1, 0]);
        v.set_frozen(false);
        v.rebuild();
        assert_eq!(v.order, [0, 1]);
    }
    #[test]
    fn idle_peak_needs_no_heap_and_still_expires() {
        let t = Instant::now();
        let mut a = Activity::default();
        for sec in 0..120 {
            assert_eq!(a.update(t + Duration::from_secs(sec), Some(0.)), Some(0.));
            assert_eq!(a.peaks.capacity(), 0);
        }
        let t = t + Duration::from_secs(120);
        assert_eq!(a.update(t, Some(12.)), Some(12.));
        assert_eq!(a.update(t + Duration::from_secs(1), Some(0.)), Some(12.));
        assert_eq!(a.update(t + Duration::from_secs(60), None), Some(0.));
        assert_eq!(a.peaks.capacity(), 0);
        assert_eq!(a.update(t + Duration::from_secs(61), None), None);
    }
    #[test]
    fn peak_expires_by_elapsed_time() {
        let t = Instant::now();
        let mut a = Activity::default();
        for (second, cpu, peak) in [
            (0, 25., 25.),
            (5, 10., 25.),
            (9, 15., 25.),
            (59, 9., 25.),
            (60, 2., 15.),
            (69, 0., 9.),
        ] {
            assert_eq!(
                a.update(t + Duration::from_secs(second), Some(cpu)),
                Some(peak)
            );
        }
        assert_eq!(a.update(t + Duration::from_secs(130), None), None);
    }
    #[test]
    fn peak_is_bound_to_process_instance() {
        let t = Instant::now();
        let mut d = Deltas::default();
        let mut r = [sample(7, 1, 0)];
        d.update(&mut r, t, 1, None);
        r[0].ticks = Some(25_000_000);
        d.update(&mut r, t + Duration::from_secs(5), 1, None);
        assert_eq!(r[0].peak, Some(50.0));
        r[0].key.born = 2;
        d.update(&mut r, t + Duration::from_secs(6), 1, None);
        assert_eq!(r[0].peak, None);
    }
    #[test]
    fn peak_sort_and_filter_maintain_order_under_load() {
        let rows = (1..=5000)
            .map(|pid| {
                let mut row = sample(pid, pid as u64, 1);
                row.search = format!("worker-{}.exe", pid % 10);
                row.threads = 5001 - pid;
                row.peak = Some(pid as f64 / 100.);
                row
            })
            .collect();
        let mut view = View {
            sort: 5,
            desc: true,
            snap: Some(Snapshot {
                rows,
                cpu: None,
                ram: None,
                at: Instant::now(),
                fallback: false,
            }),
            ..Default::default()
        };
        view.rebuild();
        assert_eq!(view.row(0).unwrap().key.pid, 5000);
        view.filter = "worker-2".into();
        view.refilter();
        assert_eq!(view.order.len(), 500);
        assert_eq!(view.row(0).unwrap().key.pid, 4992);
        view.filter = "3881".into();
        view.refilter();
        assert_eq!(view.row(0).unwrap().key.pid, 3881);
        view.filter.clear();
        view.refilter();
        assert_eq!(view.order.len(), 5000);
        view.desc = false;
        view.rebuild();
        assert_eq!(view.row(0).unwrap().key.pid, 1);
    }
    #[test]
    fn optional_columns_sort_full_precision_with_missing_last() {
        let mut a = sample(1, 1, 1);
        let mut b = sample(2, 2, 2);
        let unknown = Row::default();
        // Same displayed age, distinct subsecond start times.
        a.age = Some(1);
        b.age = Some(1);
        assert_eq!(unknown.label(11), "—");
        assert_eq!(unknown.label(12), "—");
        a.io = Some([1024, 1048576]);
        b.io = Some([1025, 0]);
        a.details = Some(Details {
            handles: 3,
            private_bytes: 337,
            session: 1,
        });
        b.details = Some(Details {
            handles: 2,
            private_bytes: 338,
            session: 1,
        });
        assert_eq!(a.label(6), "1.0 KiB/s");
        assert_eq!(a.label(7), "1.0 MiB/s");
        assert_eq!(b.label(7), "0 B/s");
        assert_eq!(unknown.label(6), "—");
        let mut v = View {
            snap: Some(Snapshot {
                rows: vec![unknown, a, b],
                cpu: None,
                ram: None,
                at: Instant::now(),
                fallback: false,
            }),
            ..Default::default()
        };
        for (sort, larger) in [(6, 2), (7, 1), (8, 1), (9, 2), (10, 2), (11, 2), (12, 1)] {
            v.sort = sort;
            for desc in [true, false] {
                v.desc = desc;
                v.rebuild();
                assert_eq!(v.order[0], if desc { larger } else { 3 - larger });
                assert_eq!(v.order[2], 0);
            }
        }
    }
    #[test]
    fn result_navigation_handles_empty_shortened_and_wrapping_lists() {
        for reverse in [true, false] {
            assert_eq!(next_match(0, None, reverse, |_| true), None);
            assert_eq!(next_match(3, Some(2), reverse, |_| false), None);
            assert_eq!(next_match(1, Some(6), reverse, |_| true), Some(0));
        }
        assert_eq!(next_match(3, Some(0), true, |_| true), Some(2));
        assert_eq!(next_match(3, Some(2), false, |_| true), Some(0));
    }
    #[test]
    fn missing_values_last() {
        assert!(compare(None, Some(3), true).is_gt());
        assert!(compare(None, Some(3), false).is_gt())
    }
}
