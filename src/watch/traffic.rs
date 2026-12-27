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

type Link = (u64, [u64; 2]);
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
            links.push((
                unsafe { row.InterfaceLuid.Value },
                [row.InOctets, row.OutOctets],
            ));
        }
    }
    links.sort_unstable_by_key(|r| r.0);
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
    for (&(a, prev), &(b, now)) in before.iter().zip(after) {
        if a != b {
            return None;
        }
        let change = delta(prev, now)?;
        for j in 0..2 {
            total[j] = total[j].checked_add(change[j])?;
        }
    }
    Some(total)
}
pub type Rates = [Option<[f64; 2]>; 2];
#[derive(Default)]
pub struct History {
    pub points: VecDeque<(Instant, Rates)>,
    pub marker: Option<Instant>,
    pub observed: [Option<[u64; 2]>; 2],
    previous: Option<Sample>,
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
    pub fn available(&self) -> [bool; 2] {
        self.previous.as_ref().map_or([false; 2], |s| {
            [
                s.disk.is_some(),
                s.links.as_ref().is_some_and(|l| !l.is_empty()),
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
        let mut rates = [None; 2];
        if let Some(prev) = &self.previous {
            let dt = s.at.saturating_duration_since(prev.at);
            if (Duration::from_millis(100)..Duration::from_secs(3)).contains(&dt) {
                let disk = prev.disk.zip(s.disk).and_then(|(a, b)| delta(a, b));
                let net = prev
                    .links
                    .as_ref()
                    .zip(s.links.as_ref())
                    .and_then(|(a, b)| network_delta(a, b));
                // Only count the exact byte deltas that produced valid rates.
                for (i, pair) in [disk, net].into_iter().enumerate() {
                    if let Some(bytes) = pair {
                        let total = self.observed[i].get_or_insert([0; 2]);
                        for j in 0..2 {
                            total[j] = total[j].saturating_add(bytes[j]);
                        }
                        rates[i] = Some(bytes.map(|v| v as f64 / dt.as_secs_f64()));
                    }
                }
            }
        }
        self.points.push_back((s.at, rates));
        while self.points.len() > 64
            || self
                .points
                .front()
                .is_some_and(|p| s.at.saturating_duration_since(p.0) > Duration::from_secs(60))
        {
            self.points.pop_front();
        }
        if self.marker.is_some_and(|at| at < self.points[0].0) {
            self.marker = None;
        }
        self.previous = Some(s);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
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
    #[test]
    fn peaks_share_a_time_and_skip_missing_intervals() {
        let start = Instant::now();
        let at = |s| start + Duration::from_secs(s);
        let mut h = History::default();
        for (t, disk, link, received) in [
            (0, 0, 1, 0),
            (1, 3, 1, 12),
            (2, 40, 2, 100),
            (3, 45, 2, 112),
            (4, 46, 2, 113),
        ] {
            h.push(Sample {
                at: at(t),
                disk: Some([disk, t]),
                links: Some(vec![(link, [received, 0])]),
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
        assert_eq!(add(0, Some([2, 10]), Some(vec![(1, [10, 20])])), [None; 2]);
        assert_eq!(
            add(500, Some([3, 14]), Some(vec![(1, [13, 25])])),
            [Some([2., 8.]), Some([6., 10.])]
        );
        assert_eq!(
            add(1500, Some([3, 14]), Some(vec![(2, [40, 90])])),
            [Some([0., 0.]), None]
        );
        assert_eq!(
            add(2500, Some([1, 20]), Some(vec![(2, [0, 100])])),
            [None; 2]
        );
        assert_eq!(
            add(5500, Some([8, 24]), Some(vec![(2, [1, 101])])),
            [None; 2]
        );
        assert_eq!(add(66000, None, None), [None; 2]);
        assert_eq!(h.points.len(), 1);
        assert_eq!(
            network_delta(&[(0, [1, 1]), (1, [2, 3])], &[(0, [4, 6]), (1, [10, 9])]),
            Some([11, 11])
        );
    }
}
