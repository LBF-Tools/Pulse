//! Physical disk and hardware network counters, only for the throughput view.
use std::{
    collections::VecDeque,
    ptr::null_mut,
    time::{Duration, Instant},
};
use windows_sys::Win32::NetworkManagement::{IpHelper::*, Ndis::IfOperStatusUp};

mod disks;
use disks::Disks;

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
pub enum DeviceId {
    Disk(u32, String),
    Adapter(u64),
}
#[derive(Clone, Copy, Debug)]
struct Timer {
    ticks: u64,
    count: u64,
    hz: u64,
}
#[derive(Debug)]
struct DeviceSample {
    idle: Option<Idle>,
    timers: [Option<Timer>; 2],
    id: DeviceId,
    bytes: [u64; 2],
    operations: Option<[u64; 2]>,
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
fn network() -> Option<Vec<DeviceSample>> {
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
            links.push(DeviceSample {
                id: DeviceId::Adapter(unsafe { row.InterfaceLuid.Value }),
                idle: None,
                timers: [None; 2],
                operations: None,
                bytes: [row.InOctets, row.OutOctets],
                name,
                speed: [row.ReceiveLinkSpeed, row.TransmitLinkSpeed],
            });
        }
    }
    links.sort_unstable_by(|a, b| a.id.cmp(&b.id));
    Some(links)
}

pub struct Source {
    disk: Option<Disks>,
}
pub struct Sample {
    pub at: Instant,
    disk: Option<[u64; 2]>,
    drives: Vec<DeviceSample>,
    links: Option<Vec<DeviceSample>>,
}
impl Source {
    pub fn new() -> Self {
        Self {
            disk: Disks::open(),
        }
    }
    pub fn read(&mut self) -> Sample {
        let (disk, drives) = self.disk.as_mut().map(Disks::read).unwrap_or_default();
        let links = network();
        Sample {
            at: Instant::now(),
            disk,
            drives,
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
fn combined_delta(
    before: &[DeviceSample],
    after: &[DeviceSample],
    operations: bool,
) -> Option<[u64; 2]> {
    if before.is_empty() || before.len() != after.len() {
        return None;
    }
    let mut total = [0u64; 2];
    for (a, b) in before.iter().zip(after) {
        if a.id != b.id {
            return None;
        }
        let change = if operations {
            delta(a.operations?, b.operations?)?
        } else {
            delta(a.bytes, b.bytes)?
        };
        for j in 0..2 {
            total[j] = total[j].checked_add(change[j])?;
        }
    }
    Some(total)
}
type Pair = [Option<f64>; 2];

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiskMetric {
    #[default]
    Bytes,
    Operations,
    Response,
    Activity,
}

// PhysicalDisk % Idle Time uses cumulative idle and elapsed 100 ns ticks.
// The provider can report slightly more idle time than the sample span.
#[derive(Clone, Copy, Debug)]
struct Idle {
    idle: u64,
    clock: u64,
}
fn activity(a: &DeviceSample, b: &DeviceSample) -> Option<f64> {
    if a.id != b.id {
        return None;
    }
    let (a, b) = (a.idle?, b.idle?);
    let elapsed = b.clock.checked_sub(a.clock)?;
    let idle = b.idle.checked_sub(a.idle)?;
    (elapsed != 0).then(|| 100. * elapsed.saturating_sub(idle) as f64 / elapsed as f64)
}

fn disk_activity(before: &[DeviceSample], after: &[DeviceSample]) -> Option<Pair> {
    if before.is_empty() || before.len() != after.len() {
        return None;
    }
    let (mut max, mut sum) = (0_f64, 0.);
    for (a, b) in before.iter().zip(after) {
        let v = activity(a, b)?;
        max = max.max(v);
        sum += v;
    }
    // A single drive needs only one trace.
    Some([
        Some(max),
        (after.len() > 1).then(|| sum / after.len() as f64),
    ])
}

// PERF_AVERAGE_TIMER uses elapsed ticks and a base count of completed
// requests. Accumulate both before dividing, across both disks and samples.
#[derive(Default, Clone, Copy)]
struct Response {
    ms: f64,
    count: u64,
}
impl Response {
    fn average(self) -> Option<f64> {
        (self.count != 0).then(|| self.ms / self.count as f64)
    }
    fn interval(before: &[DeviceSample], after: &[DeviceSample], j: usize) -> Option<Self> {
        if before.is_empty() || before.len() != after.len() {
            return None;
        }
        let mut sum = Self::default();
        for (a, b) in before.iter().zip(after) {
            let (old, new) = (a.timers[j]?, b.timers[j]?);
            if a.id != b.id || old.hz != new.hz || new.hz == 0 {
                return None;
            }
            let ticks = new.ticks.checked_sub(old.ticks)?;
            let count = new.count.checked_sub(old.count)?;
            if count > 0 {
                sum.ms += ticks as f64 * 1000. / new.hz as f64;
                sum.count = sum.count.checked_add(count)?;
            }
        }
        Some(sum)
    }
}

// The newest element always corresponds to the newest chart sample, including
// gaps. A shorter series means the device appeared after the chart was opened.
#[derive(Default)]
struct Series {
    rates: VecDeque<Pair>,
    total: Option<[u64; 2]>,
}
impl Series {
    fn push(&mut self, change: Option<[u64; 2]>, seconds: f64, len: usize) {
        let rate = change.map_or([None; 2], |values| {
            let sum = self.total.get_or_insert([0; 2]);
            for j in 0..2 {
                sum[j] = sum[j].saturating_add(values[j]);
            }
            values.map(|v| Some(v as f64 / seconds))
        });
        self.record(rate, len);
    }
    fn record(&mut self, rate: Pair, len: usize) {
        while self.rates.len() >= len {
            self.rates.pop_front();
        }
        self.rates.push_back(rate);
    }
}
pub struct Device {
    pub id: DeviceId,
    pub name: String,
    pub speed: [u64; 2],
    pub active: bool,
    series: Tracks,
    last_seen: Instant,
}

#[derive(Default)]
struct Tracks {
    bytes: Series,
    ops: Series,
    response: Series,
    activity: Series,
    elapsed: [Response; 2],
}
impl Tracks {
    fn get(&self, metric: DiskMetric) -> &Series {
        match metric {
            DiskMetric::Bytes => &self.bytes,
            DiskMetric::Operations => &self.ops,
            DiskMetric::Response => &self.response,
            DiskMetric::Activity => &self.activity,
        }
    }
    fn push_disk(
        &mut self,
        before: Option<&[DeviceSample]>,
        after: &[DeviceSample],
        seconds: f64,
        len: usize,
    ) {
        self.ops.push(
            before.and_then(|b| combined_delta(b, after, true)),
            seconds,
            len,
        );
        let pair = std::array::from_fn(|j| {
            let value = Response::interval(before?, after, j)?;
            self.elapsed[j].ms += value.ms;
            self.elapsed[j].count = self.elapsed[j].count.saturating_add(value.count);
            value.average()
        });
        self.response.record(pair, len);
    }
}

#[derive(Default)]
struct Group {
    aggregate: Tracks,
    devices: Vec<Device>,
    chosen: Option<DeviceId>,
}
impl Group {
    fn selected(&self) -> Option<&Device> {
        let id = self.chosen.as_ref()?;
        self.devices.iter().find(|a| &a.id == id)
    }
    fn tracks(&self) -> &Tracks {
        self.selected().map_or(&self.aggregate, |a| &a.series)
    }
    fn reset(&mut self) {
        self.aggregate = Tracks::default();
        self.devices.retain_mut(|a| {
            a.series = Tracks::default();
            a.active = false;
            Some(&a.id) == self.chosen.as_ref()
        });
    }
    fn push(
        &mut self,
        before: Option<&[DeviceSample]>,
        after: &[DeviceSample],
        tick: Tick,
        disk_total: Option<[u64; 2]>,
    ) {
        let Tick {
            at,
            len,
            seconds,
            disk,
        } = tick;
        let aggregate = if disk {
            // Keep the native total even when a provider only exposes the total.
            // A new instance can bring a lifetime counter into that total.
            before
                .filter(|old| old.iter().map(|d| &d.id).eq(after.iter().map(|d| &d.id)))
                .and(disk_total)
        } else {
            before.and_then(|b| combined_delta(b, after, false))
        };
        self.aggregate.bytes.push(aggregate, seconds, len);
        let average = if disk {
            self.aggregate.push_disk(before, after, seconds, len);
            let pair = before
                .and_then(|b| disk_activity(b, after))
                .unwrap_or_default();
            self.aggregate.activity.record(pair, len);
            pair[1]
        } else {
            None
        };
        for a in &mut self.devices {
            a.active = false;
        }
        for sample in after {
            let i = self
                .devices
                .iter()
                .position(|a| a.id == sample.id)
                .unwrap_or_else(|| {
                    self.devices.push(Device {
                        id: sample.id.clone(),
                        name: String::new(),
                        speed: sample.speed,
                        active: true,
                        series: Tracks::default(),
                        last_seen: at,
                    });
                    self.devices.len() - 1
                });
            let a = &mut self.devices[i];
            if a.name != sample.name {
                a.name.clone_from(&sample.name);
            }
            a.speed = sample.speed;
            a.active = true;
            a.last_seen = at;
            let prior = before.and_then(|list| {
                let i = list.binary_search_by(|l| l.id.cmp(&sample.id)).ok()?;
                Some(&list[i])
            });
            a.series.bytes.push(
                prior.and_then(|p| delta(p.bytes, sample.bytes)),
                seconds,
                len,
            );
            if disk {
                a.series
                    .activity
                    .record([prior.and_then(|old| activity(old, sample)), average], len);
                a.series.push_disk(
                    prior.map(std::slice::from_ref),
                    std::slice::from_ref(sample),
                    seconds,
                    len,
                );
            }
        }
        self.devices.retain_mut(|a| {
            if !a.active {
                a.series.bytes.push(None, seconds, len);
                if disk {
                    a.series.push_disk(None, &[], seconds, len);
                    a.series.activity.record([None; 2], len);
                }
            }
            Some(&a.id) == self.chosen.as_ref()
                || at.saturating_duration_since(a.last_seen) <= Duration::from_secs(60)
        });
    }
}
struct Tick {
    at: Instant,
    len: usize,
    seconds: f64,
    disk: bool,
}

pub type Rates = [Pair; 2];
#[derive(Default)]
pub struct History {
    pub points: VecDeque<(Instant, Rates)>,
    pub marker: Option<Instant>,
    pub observed: [Option<[u64; 2]>; 2],
    previous: Option<Sample>,
    groups: [Group; 2],
    pub metric: DiskMetric,
    pub bits: bool,
}
impl History {
    pub fn span(&self) -> f64 {
        super::timeline::span(&self.points)
    }
    pub fn near(&self, fraction: f64, group: usize) -> Option<Instant> {
        super::timeline::near(&self.points, fraction, |r| {
            r[group].iter().any(Option::is_some)
        })
    }
    pub fn seek(&mut self, newer: bool) {
        self.marker = super::timeline::seek(&self.points, self.marker, newer, |r| {
            r.iter().flatten().any(Option::is_some)
        });
    }
    pub fn peak(&self, group: usize, direction: usize) -> Option<(Instant, f64)> {
        self.points
            .iter()
            .filter_map(|(at, r)| Some((*at, r[group][direction]?)))
            .max_by(|a, b| a.1.total_cmp(&b.1))
    }
    pub fn selected(&self) -> Rates {
        self.marker
            .and_then(|at| self.points.iter().find(|p| p.0 == at))
            .or_else(|| self.points.back())
            .map(|p| p.1)
            .unwrap_or_default()
    }
    pub fn device(&self, group: usize) -> Option<&Device> {
        self.groups[group].selected()
    }
    pub fn devices(&self, group: usize) -> &[Device] {
        &self.groups[group].devices
    }
    pub fn choose(&mut self, group: usize, id: Option<DeviceId>) {
        let g = &mut self.groups[group];
        if id
            .as_ref()
            .is_some_and(|id| !g.devices.iter().any(|a| &a.id == id))
        {
            return;
        }
        g.chosen = id;
        self.project(group);
    }
    pub fn busiest(&self) -> Option<&str> {
        if self.metric != DiskMetric::Activity || self.device(0).is_some() {
            return None;
        }
        let offset = match self.marker {
            Some(at) => self.points.iter().rev().position(|p| p.0 == at)?,
            None => 0,
        };
        let pair = self.points.iter().rev().nth(offset)?.1[0];
        let high = pair[0]?;
        if high == 0. || pair[1].is_none() {
            return None;
        }
        // Every series ends at the newest tick, even across disconnects.
        self.devices(0).iter().find_map(|device| {
            let values = &device.series.activity.rates;
            let value = values.get(values.len().checked_sub(offset + 1)?)?[0]?;
            (value == high).then_some(device.name.as_str())
        })
    }
    pub fn response_mean(&self) -> Pair {
        self.groups[0].tracks().elapsed.map(Response::average)
    }
    pub fn set_metric(&mut self, metric: DiskMetric) {
        self.metric = metric;
        self.project(0);
    }
    fn project(&mut self, group: usize) {
        let series = self.groups[group].tracks().get(self.metric_for(group));
        self.observed[group] = series.total;
        let mut rates = series.rates.iter().rev();
        for (_, frame) in self.points.iter_mut().rev() {
            frame[group] = rates.next().copied().unwrap_or_default();
        }
    }
    pub fn reset(&mut self) {
        self.points.clear();
        self.previous = None;
        self.marker = None;
        self.observed = [None; 2];
        for g in &mut self.groups {
            g.reset();
        }
    }
    fn metric_for(&self, group: usize) -> DiskMetric {
        if group == 0 {
            self.metric
        } else {
            DiskMetric::Bytes
        }
    }
    pub fn has_metric(&self, metric: DiskMetric) -> bool {
        if self.groups[0]
            .tracks()
            .get(metric)
            .rates
            .iter()
            .flatten()
            .any(Option::is_some)
        {
            return true;
        }
        let Some(s) = self.previous.as_ref() else {
            return false;
        };
        let supports = |d: &DeviceSample| match metric {
            DiskMetric::Bytes => true,
            DiskMetric::Operations => d.operations.is_some(),
            DiskMetric::Response => d.timers.iter().any(Option::is_some),
            DiskMetric::Activity => d.idle.is_some(),
        };
        if let Some(device) = self.device(0) {
            s.drives.iter().any(|d| d.id == device.id && supports(d))
        } else {
            !s.drives.is_empty() && s.drives.iter().all(supports)
        }
    }
    pub fn available(&self) -> [bool; 2] {
        self.previous.as_ref().map_or([false; 2], |s| {
            [
                self.device(0)
                    .map_or(s.disk.is_some() || !s.drives.is_empty(), |a| a.active),
                self.device(1)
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
        let disk = prev.and_then(|p| match (p.disk, s.disk) {
            (Some(a), Some(b)) => delta(a, b),
            (None, None) => combined_delta(&p.drives, &s.drives, false),
            _ => None,
        });
        while self.points.len() >= 64
            || self
                .points
                .front()
                .is_some_and(|p| s.at.saturating_duration_since(p.0) > Duration::from_secs(60))
        {
            self.points.pop_front();
        }
        let len = self.points.len() + 1;
        let tick = |disk| Tick {
            at: s.at,
            len,
            seconds,
            disk,
        };
        self.groups[0].push(
            prev.map(|p| p.drives.as_slice()),
            &s.drives,
            tick(true),
            disk,
        );
        self.groups[1].push(
            prev.and_then(|p| p.links.as_deref()),
            s.links.as_deref().unwrap_or_default(),
            tick(false),
            None,
        );
        let rates = std::array::from_fn(|i| {
            let series = self.groups[i].tracks().get(self.metric_for(i));
            self.observed[i] = series.total;
            series.rates.back().copied().unwrap_or_default()
        });
        self.points.push_back((s.at, rates));
        if self.marker.is_some_and(|at| at < self.points[0].0) {
            self.marker = None;
        }
        self.previous = Some(s);
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn link(id: u64, bytes: [u64; 2]) -> DeviceSample {
        DeviceSample {
            id: DeviceId::Adapter(id),
            bytes,
            idle: None,
            timers: [None; 2],
            operations: None,
            name: format!("Adapter {id}"),
            speed: [100_000_000; 2],
        }
    }
    #[test]
    #[ignore]
    fn live_traffic() {
        let start = Instant::now();
        let mut source = Source::new();
        eprintln!("open {:?}", start.elapsed());
        let mut h = History::default();
        for _ in 0..3 {
            let now = Instant::now();
            let s = source.read();
            eprintln!(
                "disk {:?}, instances {:?}, links {:?} in {:?}",
                s.disk,
                s.drives,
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
            h.set_metric(DiskMetric::Response);
            eprintln!(
                "ms/op {:?}, session mean {:?}",
                h.selected()[0],
                h.response_mean()
            );
            h.set_metric(DiskMetric::Activity);
            eprintln!("active % {:?}, busiest {:?}", h.selected()[0], h.busiest());
            h.set_metric(DiskMetric::Bytes);
            std::thread::sleep(Duration::from_millis(500));
        }
    }
    fn sample(start: Instant, t: u64, links: Vec<DeviceSample>) -> Sample {
        Sample {
            at: start + Duration::from_secs(t),
            disk: Some([10 * t, 20 * t]),
            drives: vec![],
            links: Some(links),
        }
    }

    fn drive(number: u32, bytes: u64, operations: Option<u64>) -> DeviceSample {
        let name = number.to_string();
        DeviceSample {
            id: DeviceId::Disk(number, name.clone()),
            name,
            bytes: [bytes, 2 * bytes],
            idle: None,
            timers: [None; 2],
            operations: operations.map(|v| [v, v * 2]),
            speed: [0; 2],
        }
    }
    fn idle_drive(number: u32, idle: u64, clock: u64) -> DeviceSample {
        let mut d = drive(number, 1, None);
        d.idle = Some(Idle { idle, clock });
        d
    }
    #[test]
    fn idle_clock_is_independent_of_sample_cadence_and_handles_overrun() {
        let old = idle_drive(0, 100, 1000);
        let result = |idle, clock| activity(&old, &idle_drive(0, idle, clock));
        assert_eq!(result(100, 1200), Some(100.));
        assert_eq!(result(150, 1200), Some(75.));
        assert_eq!(result(301, 1200), Some(0.));
        assert_eq!(result(99, 1200), None);
        assert_eq!(result(150, 1000), None);
        assert_eq!(result(150, 999), None);
        assert_eq!(activity(&old, &drive(0, 2, None)), None);
        assert_eq!(activity(&old, &idle_drive(1, 200, 1200)), None);
    }
    #[test]
    fn busiest_disk_follows_the_marker_across_device_and_metric_changes() {
        let mut h = History::default();
        let start = Instant::now();
        for (t, a, b) in [(0, 0, 0), (1, 20, 90), (2, 110, 100), (3, 210, 200)] {
            let mut s = sample(start, t, vec![link(0, [t, t * 2])]);
            s.drives = vec![idle_drive(0, a, t * 100), idle_drive(1, b, t * 100)];
            h.push(s);
        }
        h.set_metric(DiskMetric::Activity);
        assert_eq!(h.selected()[0], [Some(0.), Some(0.)]);
        assert_eq!(h.busiest(), None);
        h.marker = h.peak(0, 0).map(|p| p.0);
        assert_eq!(h.busiest(), Some("1"));
        assert_eq!(h.selected()[0], [Some(90.), Some(50.)]);
        h.seek(false);
        assert_eq!(h.busiest(), Some("0"));
        assert_eq!(h.selected(), [[Some(80.), Some(45.)], [Some(1.), Some(2.)]]);
        h.choose(0, Some(DeviceId::Disk(1, "1".into())));
        assert_eq!(h.busiest(), None);
        assert_eq!(h.selected()[0], [Some(10.), Some(45.)]);
        h.set_metric(DiskMetric::Bytes);
        h.choose(0, None);
        h.set_metric(DiskMetric::Activity);
        assert_eq!(h.busiest(), Some("0"));
        h.reset();
        assert_eq!(h.metric, DiskMetric::Activity);
        assert_eq!(h.busiest(), None);
    }
    #[test]
    fn activity_survives_drive_changes_without_false_system_peaks() {
        let mut h = History::default();
        let start = Instant::now();
        h.set_metric(DiskMetric::Activity);
        for t in 0..5 {
            let mut s = sample(start, t, vec![]);
            s.drives = vec![idle_drive(0, t * 25, t * 100)];
            if t == 2 || t == 3 {
                s.drives.push(idle_drive(1, 10, t * 100));
            }
            h.push(s);
        }
        assert_eq!(h.points[1].1[0], [Some(75.), None]);
        assert_eq!(h.points[2].1[0], [None; 2]);
        assert_eq!(h.points[3].1[0], [Some(100.), Some(87.5)]);
        assert_eq!(h.points[4].1[0], [None; 2]);
        h.marker = Some(h.points[3].0);
        assert_eq!(h.busiest(), Some("1"));
        h.choose(0, Some(DeviceId::Disk(0, "0".into())));
        assert_eq!(h.points[2].1[0], [Some(75.), None]);
        assert_eq!(h.points[4].1[0], [Some(75.), None]);
    }

    fn timed_drive(id: u32, ticks: [u64; 2], counts: [u64; 2]) -> DeviceSample {
        let mut d = drive(id, 1, None);
        d.timers = std::array::from_fn(|j| {
            Some(Timer {
                ticks: ticks[j],
                count: counts[j],
                hz: 10_000_000,
            })
        });
        d
    }
    #[test]
    fn response_weights_requests_across_drives_and_intervals() {
        let mut h = History::default();
        let start = Instant::now();
        for (t, first, second) in [
            (
                0,
                timed_drive(0, [0, 0], [0, 0]),
                timed_drive(1, [0, 0], [0, 0]),
            ),
            (
                1,
                timed_drive(0, [90_000, 0], [9, 0]),
                timed_drive(1, [110_000, 0], [1, 0]),
            ),
            (
                2,
                timed_drive(0, [90_000, 0], [9, 2]),
                timed_drive(1, [510_000, 0], [3, 0]),
            ),
        ] {
            let mut s = sample(start, t, vec![link(0, [t, t])]);
            s.drives = vec![first, second];
            h.push(s);
        }
        let marker = Some(start + Duration::from_secs(1));
        h.marker = marker;
        h.set_metric(DiskMetric::Response);
        assert!(h.has_metric(DiskMetric::Response));
        assert_eq!(h.selected(), [[Some(2.), None], [Some(1.), Some(1.)]]);
        assert_eq!(h.response_mean(), [Some(5.), Some(0.)]);
        assert_eq!(h.peak(0, 0), Some((start + Duration::from_secs(2), 20.)));
        h.choose(0, Some(DeviceId::Disk(0, "0".into())));
        assert_eq!(h.marker, marker);
        assert_eq!(h.selected()[0], [Some(1.), None]);
        h.marker = None;
        assert_eq!(h.selected()[0], [None, Some(0.)]);
        assert_eq!(h.near(1., 0), Some(start + Duration::from_secs(2)));
        h.reset();
        assert_eq!(h.metric, DiskMetric::Response);
        assert_eq!(h.response_mean(), [None; 2]);
    }
    #[test]
    fn response_gaps_are_per_direction_and_do_not_bridge_device_changes() {
        let mut h = History::default();
        h.set_metric(DiskMetric::Response);
        let start = Instant::now();
        let mut readings = Vec::new();
        for (t, mut d) in [
            (0, timed_drive(0, [100, 100], [1, 1])),
            (1, timed_drive(0, [100, 100], [1, 1])),
            (2, timed_drive(0, [50, 10100], [2, 2])),
            (3, timed_drive(0, [10050, 20100], [3, 1])),
            (4, timed_drive(0, [20050, 30100], [4, 2])),
            (5, timed_drive(1, [50000, 50000], [10, 10])),
            (10, timed_drive(1, [60000, 60000], [11, 11])),
        ] {
            if t == 4 {
                d.timers[0] = None;
            }
            let mut s = sample(start, t, vec![]);
            s.drives = vec![d];
            h.push(s);
            readings.push(h.selected()[0]);
            assert!(h.has_metric(DiskMetric::Response));
        }
        assert_eq!(
            readings,
            [
                [None; 2],
                [None; 2],
                [None, Some(1.)],
                [Some(1.), None],
                [None, Some(1.)],
                [None; 2],
                [None; 2]
            ]
        );
        assert_eq!(h.response_mean(), [Some(1.), Some(1.)]);
    }
    #[test]
    fn switching_drive_and_metric_keeps_network_and_marker() {
        let mut h = History::default();
        let start = Instant::now();
        for t in 0..=3 {
            let mut s = sample(start, t, vec![link(0, [t, 2 * t])]);
            s.disk = Some([110 * t, 220 * t]);
            s.drives = vec![
                drive(0, 100 * t, Some(3 * t)),
                drive(1, 10 * t, Some(4 * t)),
            ];
            h.push(s);
        }
        let marker = Some(start + Duration::from_secs(2));
        h.marker = marker;
        assert_eq!(h.selected()[0], [Some(110.), Some(220.)]);
        h.set_metric(DiskMetric::Operations);
        assert!(h.has_metric(DiskMetric::Operations));
        assert_eq!(h.selected()[0], [Some(7.), Some(14.)]);
        h.choose(0, Some(DeviceId::Disk(1, "1".into())));
        assert_eq!(h.observed[0], Some([12, 24]));
        assert_eq!(h.selected(), [[Some(4.), Some(8.)], [Some(1.), Some(2.)]]);
        h.set_metric(DiskMetric::Bytes);
        assert_eq!(h.selected()[0], [Some(10.), Some(20.)]);
        assert_eq!(h.observed[0], Some([30, 60]));
        assert_eq!(h.marker, marker);
        h.reset();
        assert_eq!(h.device(0).unwrap().name, "1");
        assert!(h.points.is_empty());
    }
    #[test]
    fn disk_churn_and_operation_resets_do_not_corrupt_byte_rates() {
        let mut h = History::default();
        let start = Instant::now();
        for t in 0..=4 {
            let mut s = sample(start, t, vec![]);
            s.drives = vec![drive(
                1,
                t * 10,
                [Some(10), Some(14), Some(2), None, Some(80)][t as usize],
            )];
            if t == 1 {
                s.drives.push(drive(2, 999999, Some(65535)));
            }
            h.push(s);
        }
        assert_eq!(h.points[1].1[0], [None; 2]);
        h.choose(0, Some(DeviceId::Disk(1, "1".into())));
        assert_eq!(h.observed[0], Some([40, 80]));
        h.set_metric(DiskMetric::Operations);
        assert_eq!(h.observed[0], Some([4, 8]));
        assert_eq!(h.points[2].1[0], [None; 2]);
        assert_eq!(h.selected()[0], [None; 2]);
        h.choose(0, Some(DeviceId::Disk(2, "2".into())));
        assert!(!h.device(0).unwrap().active);
        assert!(h.peak(0, 0).is_none());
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
        assert_eq!(h.selected()[1], [Some(16.), Some(12.)]);
        let marker = Some(start + Duration::from_secs(1));
        h.marker = marker;
        assert_eq!(h.selected()[1], [None; 2]);
        h.choose(1, Some(DeviceId::Adapter(10)));
        assert_eq!(
            h.selected(),
            [[Some(10.), Some(20.)], [Some(10.), Some(30.)]]
        );
        assert_eq!(h.observed[1], Some([17, 36]));
        h.choose(1, Some(DeviceId::Adapter(20)));
        assert_eq!(h.selected()[1], [None; 2]);
        assert_eq!(h.peak(1, 0), Some((start + Duration::from_secs(2), 9.)));
        assert_eq!(h.marker, marker);
        assert_eq!(h.observed[1], Some([9, 6]));
        h.choose(1, Some(DeviceId::Adapter(99)));
        assert_eq!(h.device(1).unwrap().id, DeviceId::Adapter(20));
        h.choose(1, None);
        assert_eq!(h.observed[1], Some([16, 12]));
        assert_eq!(h.selected()[1], [None; 2]);
        h.marker = None;
        assert_eq!(h.selected()[1], [Some(16.), Some(12.)]);
    }

    #[test]
    fn unplug_reset_and_rename_never_mix_interfaces() {
        let mut h = History::default();
        let start = Instant::now();
        h.push(sample(start, 0, vec![link(1, [0, 0]), link(2, [1, 1])]));
        h.choose(1, Some(DeviceId::Adapter(2)));
        h.bits = true;
        h.push(sample(start, 1, vec![link(1, [1, 1])]));
        assert!(!h.device(1).unwrap().active);
        assert_eq!(h.selected()[1], [None; 2]);
        h.push(sample(start, 2, vec![link(2, [9999, 9999])]));
        assert_eq!(h.selected()[1], [None; 2]);
        let mut renamed = link(2, [10003, 10000]);
        renamed.name = "renamed".into();
        h.push(sample(start, 3, vec![renamed]));
        assert_eq!(h.device(1).unwrap().name, "renamed");
        assert_eq!(h.selected()[1], [Some(4.), Some(1.)]);
        h.push(sample(start, 4, vec![link(2, [0, 0])]));
        assert_eq!(h.observed[1], Some([4, 1]));
        assert_eq!(h.selected()[1], [None; 2]);
        h.push(sample(start, 70, vec![]));
        assert_eq!(h.devices(1).len(), 1);
        assert_eq!(h.peak(1, 0), None);
        h.reset();
        assert_eq!(h.device(1).unwrap().id, DeviceId::Adapter(2));
        assert!(h.bits && h.points.is_empty());
        assert_eq!(h.observed, [None; 2]);
        h.push(sample(start, 71, vec![link(2, [100, 300])]));
        assert_eq!(h.selected()[1], [None; 2]);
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
        h.choose(1, Some(DeviceId::Adapter(1)));
        assert_eq!(h.points.len(), 61);
        assert_eq!(h.points[0].1[1], [Some(59.), Some(1.)]);
        assert_eq!(h.observed[1], Some([8100, 90]));
        h.choose(1, None);
        assert_eq!(h.selected()[1], [Some(184.), Some(3.)]);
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
                drives: vec![],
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
        assert_eq!(h.selected(), [[Some(37.), Some(1.)], [None; 2]]);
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
            drives: vec![],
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
            drives: vec![],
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
                drives: vec![],
                links,
            });
            h.points.back().unwrap().1
        };
        assert_eq!(
            add(0, Some([2, 10]), Some(vec![link(1, [10, 20])])),
            [[None; 2]; 2]
        );
        assert_eq!(
            add(500, Some([3, 14]), Some(vec![link(1, [13, 25])])),
            [[Some(2.), Some(8.)], [Some(6.), Some(10.)]]
        );
        assert_eq!(
            add(1500, Some([3, 14]), Some(vec![link(2, [40, 90])])),
            [[Some(0.), Some(0.)], [None; 2]]
        );
        assert_eq!(
            add(2500, Some([1, 20]), Some(vec![link(2, [0, 100])])),
            [[None; 2]; 2]
        );
        assert_eq!(
            add(5500, Some([8, 24]), Some(vec![link(2, [1, 101])])),
            [[None; 2]; 2]
        );
        assert_eq!(add(66000, None, None), [[None; 2]; 2]);
        assert_eq!(h.points.len(), 1);
        assert_eq!(
            combined_delta(
                &[link(0, [1, 1]), link(1, [2, 3])],
                &[link(0, [4, 6]), link(1, [10, 9])],
                false
            ),
            Some([11, 11])
        );
    }
}
