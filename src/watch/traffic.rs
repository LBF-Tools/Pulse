//! Physical disk and hardware network counters, only for the throughput view.
use std::{
    collections::VecDeque,
    ptr::{null, null_mut},
    time::{Duration, Instant},
};
use windows_sys::{
    core::w,
    Win32::{
        NetworkManagement::{IpHelper::*, Ndis::IfOperStatusUp},
        System::Performance::*,
    },
};

struct Disks {
    query: PDH_HQUERY,
    counters: [PDH_HCOUNTER; 2],
}
impl Drop for Disks {
    fn drop(&mut self) {
        unsafe {
            PdhCloseQuery(self.query);
        }
    }
}
impl Disks {
    fn open() -> Option<Self> {
        let mut query = null_mut();
        if unsafe { PdhOpenQueryW(null(), 0, &mut query) } != 0 {
            return None;
        }
        let mut disk = Self {
            query,
            counters: [null_mut(); 2],
        };
        for (handle, name) in disk.counters.iter_mut().zip([
            w!(r"\PhysicalDisk(_Total)\Disk Read Bytes/sec"),
            w!(r"\PhysicalDisk(_Total)\Disk Write Bytes/sec"),
        ]) {
            if unsafe { PdhAddEnglishCounterW(query, name, 0, handle) } != 0 {
                return None;
            }
        }
        Some(disk)
    }
    fn read(&self) -> Option<[u64; 2]> {
        if unsafe { PdhCollectQueryData(self.query) } != 0 {
            return None;
        }
        let mut values = [0; 2];
        for (value, handle) in values.iter_mut().zip(self.counters) {
            let mut raw = PDH_RAW_COUNTER::default();
            if unsafe { PdhGetRawCounterValue(handle, null_mut(), &mut raw) } != 0
                || !matches!(raw.CStatus, PDH_CSTATUS_VALID_DATA | PDH_CSTATUS_NEW_DATA)
            {
                return None;
            }
            *value = u64::try_from(raw.FirstValue).ok()?;
        }
        Some(values)
    }
}

#[derive(Debug)]
struct Link {
    id: u64,
    bytes: [u64; 2],
    name: String,
    speed: [u64; 2],
}
struct Table(*mut MIB_IF_TABLE2);
impl Drop for Table {
    fn drop(&mut self) {
        unsafe {
            FreeMibTable(self.0.cast());
        }
    }
}
fn network() -> Option<Vec<Link>> {
    let mut raw = null_mut();
    if unsafe { GetIfTable2Ex(MibIfTableRaw, &mut raw) } != 0 || raw.is_null() {
        return None;
    }
    let table = Table(raw);
    // IP Helper owns the trailing flexible array until FreeMibTable.
    let rows = unsafe {
        std::slice::from_raw_parts(
            std::ptr::addr_of!((*table.0).Table).cast::<MIB_IF_ROW2>(),
            (*table.0).NumEntries as usize,
        )
    };
    let mut links = Vec::new();
    for row in rows {
        // netioapi.h: HardwareInterface is bit 0 and FilterInterface is bit 1.
        // Excluding filter and virtual layers prevents counting one packet twice.
        if row.OperStatus == IfOperStatusUp && row.InterfaceAndOperStatusFlags._bitfield & 3 == 1 {
            let len = row
                .Alias
                .iter()
                .position(|&v| v == 0)
                .unwrap_or(row.Alias.len());
            let name = if len == 0 {
                format!("Interface {}", row.InterfaceIndex)
            } else {
                String::from_utf16_lossy(&row.Alias[..len])
            };
            links.push(Link {
                id: unsafe { row.InterfaceLuid.Value },
                bytes: [row.InOctets, row.OutOctets],
                name,
                speed: [row.ReceiveLinkSpeed, row.TransmitLinkSpeed],
            });
        }
    }
    links.sort_unstable_by_key(|r| r.id);
    Some(links)
}

pub struct Source {
    disk: Option<Disks>,
}
pub struct Sample {
    pub at: Instant,
    disk: Option<[u64; 2]>,
    links: Option<Vec<Link>>,
}
impl Source {
    pub fn new() -> Self {
        Self {
            disk: Disks::open(),
        }
    }
    pub fn read(&self) -> Sample {
        let disk = self.disk.as_ref().and_then(Disks::read);
        let links = network();
        Sample {
            at: Instant::now(),
            disk,
            links,
        }
    }
}
fn delta(before: [u64; 2], after: [u64; 2]) -> Option<[u64; 2]> {
    Some([
        after[0].checked_sub(before[0])?,
        after[1].checked_sub(before[1])?,
    ])
}
fn network_delta(before: &[Link], after: &[Link]) -> Option<[u64; 2]> {
    if before.is_empty() || before.len() != after.len() {
        return None;
    }
    let mut total = [0u64; 2];
    for (a, b) in before.iter().zip(after) {
        if a.id != b.id {
            return None;
        }
        let change = delta(a.bytes, b.bytes)?;
        for j in 0..2 {
            total[j] = total[j].checked_add(change[j])?;
        }
    }
    Some(total)
}
type Pair = Option<[f64; 2]>;

fn measure(total: &mut Option<[u64; 2]>, change: Option<[u64; 2]>, seconds: f64) -> Pair {
    let bytes = change?;
    let sum = total.get_or_insert([0; 2]);
    for j in 0..2 {
        sum[j] = sum[j].saturating_add(bytes[j]);
    }
    Some(bytes.map(|v| v as f64 / seconds))
}

// The newest element always corresponds to the newest chart sample, including
// gaps. A shorter series means the adapter appeared after the chart was opened.
#[derive(Default)]
struct Series {
    rates: VecDeque<Pair>,
    total: Option<[u64; 2]>,
}
impl Series {
    fn push(&mut self, change: Option<[u64; 2]>, seconds: f64, len: usize) -> Pair {
        let rate = measure(&mut self.total, change, seconds);
        while self.rates.len() >= len {
            self.rates.pop_front();
        }
        self.rates.push_back(rate);
        rate
    }
}
pub struct Adapter {
    pub id: u64,
    pub name: String,
    pub speed: [u64; 2],
    pub active: bool,
    series: Series,
    last_seen: Instant,
}

pub type Rates = [Option<[f64; 2]>; 2];
#[derive(Default)]
pub struct History {
    pub points: VecDeque<(Instant, Rates)>,
    pub marker: Option<Instant>,
    pub observed: [Option<[u64; 2]>; 2],
    previous: Option<Sample>,
    aggregate: Series,
    pub adapters: Vec<Adapter>,
    chosen: Option<u64>,
    pub bits: bool,
}
impl History {
    pub fn span(&self) -> f64 {
        super::timeline::span(&self.points)
    }
    pub fn near(&self, fraction: f64, group: usize) -> Option<Instant> {
        super::timeline::near(&self.points, fraction, |r| r[group].is_some())
    }
    pub fn seek(&mut self, newer: bool) {
        self.marker = super::timeline::seek(&self.points, self.marker, newer, |r| {
            r.iter().any(Option::is_some)
        });
    }
    pub fn peak(&self, group: usize, direction: usize) -> Option<(Instant, f64)> {
        self.points
            .iter()
            .filter_map(|(at, r)| Some((*at, r[group]?[direction])))
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }
    pub fn selected(&self) -> Rates {
        self.marker
            .and_then(|at| self.points.iter().find(|p| p.0 == at))
            .or_else(|| self.points.back())
            .map(|p| p.1)
            .unwrap_or_default()
    }
    pub fn adapter(&self) -> Option<&Adapter> {
        let id = self.chosen?;
        self.adapters.iter().find(|a| a.id == id)
    }
    pub fn choose(&mut self, id: Option<u64>) {
        let series = match id {
            Some(id) => {
                let Some(a) = self.adapters.iter().find(|a| a.id == id) else {
                    return;
                };
                &a.series
            }
            None => &self.aggregate,
        };
        self.chosen = id;
        self.observed[1] = series.total;
        let mut rates = series.rates.iter().rev();
        for (_, frame) in self.points.iter_mut().rev() {
            frame[1] = rates.next().copied().flatten();
        }
    }
    pub fn reset(&mut self) {
        self.points.clear();
        self.previous = None;
        self.marker = None;
        self.observed = [None; 2];
        self.aggregate = Series::default();
        self.adapters.retain_mut(|a| {
            a.series = Series::default();
            a.active = false;
            Some(a.id) == self.chosen
        });
    }
    pub fn available(&self) -> [bool; 2] {
        self.previous.as_ref().map_or([false; 2], |s| {
            [
                s.disk.is_some(),
                self.adapter()
                    .map_or_else(|| self.links() > 0, |a| a.active),
            ]
        })
    }
    pub fn links(&self) -> usize {
        self.previous
            .as_ref()
            .and_then(|s| s.links.as_ref())
            .map_or(0, Vec::len)
    }
    pub fn push(&mut self, s: Sample) {
        let prev = self.previous.as_ref().filter(|prev| {
            let dt = s.at.saturating_duration_since(prev.at);
            (Duration::from_millis(100)..Duration::from_secs(3)).contains(&dt)
        });
        let seconds = prev.map_or(0., |p| s.at.duration_since(p.at).as_secs_f64());
        let disk = prev.and_then(|p| delta(p.disk?, s.disk?));
        let before = prev.and_then(|p| p.links.as_deref());
        let after = s.links.as_deref().unwrap_or_default();
        let aggregate = before.and_then(|b| network_delta(b, after));
        while self.points.len() >= 64
            || self
                .points
                .front()
                .is_some_and(|p| s.at.saturating_duration_since(p.0) > Duration::from_secs(60))
        {
            self.points.pop_front();
        }
        let len = self.points.len() + 1;
        let read = measure(&mut self.observed[0], disk, seconds);
        let all = self.aggregate.push(aggregate, seconds, len);
        let mut net = if self.chosen.is_none() {
            self.observed[1] = self.aggregate.total;
            all
        } else {
            None
        };
        for a in &mut self.adapters {
            a.active = false;
        }
        for link in after {
            let at = self
                .adapters
                .iter()
                .position(|a| a.id == link.id)
                .unwrap_or_else(|| {
                    self.adapters.push(Adapter {
                        id: link.id,
                        name: String::new(),
                        speed: link.speed,
                        active: true,
                        series: Series::default(),
                        last_seen: s.at,
                    });
                    self.adapters.len() - 1
                });
            let a = &mut self.adapters[at];
            if a.name != link.name {
                a.name.clone_from(&link.name);
            }
            a.speed = link.speed;
            a.active = true;
            a.last_seen = s.at;
            let change = before.and_then(|links| {
                let i = links.binary_search_by_key(&link.id, |l| l.id).ok()?;
                delta(links[i].bytes, link.bytes)
            });
            let rate = a.series.push(change, seconds, len);
            if Some(a.id) == self.chosen {
                net = rate;
                self.observed[1] = a.series.total;
            }
        }
        self.adapters.retain_mut(|a| {
            if !a.active {
                a.series.push(None, seconds, len);
            }
            Some(a.id) == self.chosen
                || s.at.saturating_duration_since(a.last_seen) <= Duration::from_secs(60)
        });
        self.points.push_back((s.at, [read, net]));
        if self.marker.is_some_and(|at| at < self.points[0].0) {
            self.marker = None;
        }
        self.previous = Some(s);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn link(id: u64, bytes: [u64; 2]) -> Link {
        Link {
            id,
            bytes,
            name: format!("Adapter {id}"),
            speed: [100_000_000; 2],
        }
    }
    #[test]
    #[ignore]
    fn live_traffic() {
        let start = Instant::now();
        let source = Source::new();
        eprintln!("open {:?}", start.elapsed());
        let mut h = History::default();
        for _ in 0..3 {
            let now = Instant::now();
            let s = source.read();
            eprintln!(
                "disk {:?}, links {:?} in {:?}",
                s.disk,
                s.links,
                now.elapsed()
            );
            h.push(s);
            eprintln!(
                "available {:?} links {} rates {:?}",
                h.available(),
                h.links(),
                h.points.back().unwrap().1
            );
            std::thread::sleep(Duration::from_millis(500));
        }
    }
    fn sample(start: Instant, t: u64, links: Vec<Link>) -> Sample {
        Sample {
            at: start + Duration::from_secs(t),
            disk: Some([10 * t, 20 * t]),
            links: Some(links),
        }
    }

    #[test]
    fn adapter_selection_replays_the_same_instant_across_changes() {
        let mut h = History::default();
        let start = Instant::now();
        h.push(sample(start, 0, vec![link(10, [100, 200])]));
        h.push(sample(
            start,
            1,
            vec![link(10, [110, 230]), link(20, [40, 20])],
        ));
        h.push(sample(
            start,
            2,
            vec![link(10, [117, 236]), link(20, [49, 26])],
        ));
        assert_eq!(h.selected()[1], Some([16., 12.]));
        let marker = Some(start + Duration::from_secs(1));
        h.marker = marker;
        assert_eq!(h.selected()[1], None);
        h.choose(Some(10));
        assert_eq!(h.selected(), [Some([10., 20.]), Some([10., 30.])]);
        assert_eq!(h.observed[1], Some([17, 36]));
        h.choose(Some(20));
        assert_eq!(h.selected()[1], None);
        assert_eq!(h.peak(1, 0), Some((start + Duration::from_secs(2), 9.)));
        assert_eq!(h.marker, marker);
        assert_eq!(h.observed[1], Some([9, 6]));
        h.choose(Some(99));
        assert_eq!(h.adapter().unwrap().id, 20);
        h.choose(None);
        assert_eq!(h.observed[1], Some([16, 12]));
        assert_eq!(h.selected()[1], None);
        h.marker = None;
        assert_eq!(h.selected()[1], Some([16., 12.]));
    }

    #[test]
    fn unplug_reset_and_rename_never_mix_interfaces() {
        let mut h = History::default();
        let start = Instant::now();
        h.push(sample(start, 0, vec![link(1, [0, 0]), link(2, [1, 1])]));
        h.choose(Some(2));
        h.bits = true;
        h.push(sample(start, 1, vec![link(1, [1, 1])]));
        assert!(!h.adapter().unwrap().active);
        assert_eq!(h.selected()[1], None);
        h.push(sample(start, 2, vec![link(2, [9999, 9999])]));
        assert_eq!(h.selected()[1], None);
        let mut renamed = link(2, [10003, 10000]);
        renamed.name = "renamed".into();
        h.push(sample(start, 3, vec![renamed]));
        assert_eq!(h.adapter().unwrap().name, "renamed");
        assert_eq!(h.selected()[1], Some([4., 1.]));
        h.push(sample(start, 4, vec![link(2, [0, 0])]));
        assert_eq!(h.observed[1], Some([4, 1]));
        assert_eq!(h.selected()[1], None);
        h.push(sample(start, 70, vec![]));
        assert_eq!(h.adapters.len(), 1);
        assert_eq!(h.peak(1, 0), None);
        h.reset();
        assert_eq!(h.adapter().unwrap().id, 2);
        assert!(h.bits && h.points.is_empty());
        assert_eq!(h.observed, [None; 2]);
        h.push(sample(start, 71, vec![link(2, [100, 300])]));
        assert_eq!(h.selected()[1], None);
    }

    #[test]
    fn switching_after_a_minute_preserves_only_visible_rates_but_all_totals() {
        let start = Instant::now();
        let mut h = History::default();
        for t in 0..=90 {
            h.push(sample(
                start,
                t,
                vec![link(1, [t * t, t]), link(2, [5 * t, 2 * t])],
            ));
        }
        h.choose(Some(1));
        assert_eq!(h.points.len(), 61);
        assert_eq!(h.points[0].1[1], Some([59., 1.]));
        assert_eq!(h.observed[1], Some([8100, 90]));
        h.choose(None);
        assert_eq!(h.selected()[1], Some([184., 3.]));
        assert_eq!(h.observed[1], Some([8550, 270]));
    }

    #[test]
    fn peaks_share_a_time_and_skip_missing_intervals() {
        let start = Instant::now();
        let at = |s| start + Duration::from_secs(s);
        let mut h = History::default();
        for (t, disk, interface, received) in [
            (0, 0, 1, 0),
            (1, 3, 1, 12),
            (2, 40, 2, 100),
            (3, 45, 2, 112),
            (4, 46, 2, 113),
        ] {
            h.push(Sample {
                at: at(t),
                disk: Some([disk, t]),
                links: Some(vec![link(interface, [received, 0])]),
            });
        }
        assert_eq!(h.observed, [Some([46, 4]), Some([25, 0])]);
        assert_eq!(h.peak(0, 0), Some((at(2), 37.)));
        assert_eq!(h.peak(1, 0), Some((at(3), 12.)));
        assert_eq!(h.span(), 5.);
        assert_eq!(h.near(0.6, 1), None);
        h.marker = h.near(0.6, 0);
        assert_eq!(h.marker, Some(at(2)));
        assert_eq!(h.selected(), [Some([37., 1.]), None]);
        h.seek(false);
        h.seek(false);
        assert_eq!(h.marker, Some(at(1)));
        for _ in 0..3 {
            h.seek(true);
        }
        assert_eq!(h.marker, None);
        h.marker = Some(at(2));
        h.push(Sample {
            at: at(63),
            disk: Some([1000, 1000]),
            links: None,
        });
        assert_eq!(h.marker, None);
        assert_eq!(h.peak(0, 0), Some((at(3), 5.)));
        assert_eq!(h.observed[0], Some([46, 4]));
        assert_eq!(h.near(0.5, 0), None);
    }

    #[test]
    fn no_rates_means_no_marker_or_totals() {
        let mut h = History::default();
        h.push(Sample {
            at: Instant::now(),
            disk: None,
            links: None,
        });
        assert_eq!(h.near(1., 0), None);
        assert_eq!(h.peak(1, 1), None);
        assert_eq!(h.observed, [None; 2]);
        h.seek(false);
        assert!(h.marker.is_none());
    }

    #[test]
    fn link_churn_gaps_and_resets_are_not_traffic() {
        let mut h = History::default();
        let start = Instant::now();
        let mut add = |t, disk, links| {
            h.push(Sample {
                at: start + Duration::from_millis(t),
                disk,
                links,
            });
            h.points.back().unwrap().1
        };
        assert_eq!(
            add(0, Some([2, 10]), Some(vec![link(1, [10, 20])])),
            [None; 2]
        );
        assert_eq!(
            add(500, Some([3, 14]), Some(vec![link(1, [13, 25])])),
            [Some([2., 8.]), Some([6., 10.])]
        );
        assert_eq!(
            add(1500, Some([3, 14]), Some(vec![link(2, [40, 90])])),
            [Some([0., 0.]), None]
        );
        assert_eq!(
            add(2500, Some([1, 20]), Some(vec![link(2, [0, 100])])),
            [None; 2]
        );
        assert_eq!(
            add(5500, Some([8, 24]), Some(vec![link(2, [1, 101])])),
            [None; 2]
        );
        assert_eq!(add(66000, None, None), [None; 2]);
        assert_eq!(h.points.len(), 1);
        assert_eq!(
            network_delta(
                &[link(0, [1, 1]), link(1, [2, 3])],
                &[link(0, [4, 6]), link(1, [10, 9])]
            ),
            Some([11, 11])
        );
    }
}
