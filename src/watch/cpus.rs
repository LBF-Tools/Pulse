//! On-demand SYSTEM_PROCESSOR_PERFORMANCE_INFORMATION (winternl.h).
mod topology;
use std::{
    collections::VecDeque,
    mem::size_of_val,
    time::{Duration, Instant},
};
pub use topology::Topology;
use windows_sys::{
    Wdk::System::SystemInformation::{
        NtQuerySystemInformation, SystemProcessorPerformanceInformation,
    },
    Win32::System::Threading::GetActiveProcessorGroupCount,
};

#[repr(C)]
#[derive(Default, Clone, Copy)]
pub struct Times {
    idle: i64,
    kernel: i64,
    user: i64,
    reserved: [i64; 2],
    reserved2: u32,
}
const _: () = assert!(size_of::<Times>() == 48);

pub fn read(count: u32) -> Option<Vec<Times>> {
    // Don't present a partial processor group as the whole machine.
    if !(1..=64).contains(&count) || unsafe { GetActiveProcessorGroupCount() } != 1 {
        return None;
    }
    let mut times = vec![Times::default(); count as usize];
    let bytes = size_of_val(times.as_slice()) as u32;
    let mut used = 0;
    let status = unsafe {
        NtQuerySystemInformation(
            SystemProcessorPerformanceInformation,
            times.as_mut_ptr().cast(),
            bytes,
            &mut used,
        )
    };
    (status >= 0 && used == bytes).then_some(times)
}

pub struct Batch {
    times: Vec<Times>,
    topology: Option<Box<Topology>>,
}
impl Batch {
    pub fn read(count: u32, cached: u32) -> Option<Self> {
        let times = read(count)?;
        let topology = (count != cached).then(|| Box::new(Topology::read(count)));
        Some(Self { times, topology })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Load {
    pub busy: f32,
    pub kernel: f32,
}
fn delta(prev: Times, now: Times) -> Option<Load> {
    let ticks = |a: i64, b: i64| u64::try_from(b).ok()?.checked_sub(u64::try_from(a).ok()?);
    let idle = ticks(prev.idle, now.idle)?;
    let kernel = ticks(prev.kernel, now.kernel)?;
    let user = ticks(prev.user, now.user)?;
    // Windows includes idle time in KernelTime.
    let active = kernel.checked_sub(idle)?;
    let total = kernel + user;
    if total == 0 {
        return None;
    }
    let percent = |n: u64| (100. * n as f64 / total as f64) as f32;
    Some(Load {
        busy: percent(active + user),
        kernel: percent(active),
    })
}

#[derive(Default)]
pub struct History {
    previous: Vec<Times>,
    // Selection always refers to a logical CPU, even in the grouped view.
    pub selected: Option<usize>,
    pub topology: Option<Box<Topology>>,
    pub grouped: bool,
    pub expanded: bool,
    pub marker: Option<Instant>,
    pub reload: bool,
    pub frames: VecDeque<(Instant, Vec<Option<Load>>)>,
}
impl History {
    pub fn span(&self) -> f64 {
        match (self.frames.front(), self.frames.back()) {
            (Some((first, _)), Some((last, _))) => last
                .saturating_duration_since(*first)
                .as_secs_f64()
                .clamp(5., 60.),
            _ => 5.,
        }
    }
    pub fn near(&self, fraction: f64) -> Option<Instant> {
        let now = self.frames.back()?.0;
        let age = (1. - fraction.clamp(0., 1.)) * self.span();
        self.frames
            .iter()
            .map(|(at, _)| {
                (
                    *at,
                    (now.saturating_duration_since(*at).as_secs_f64() - age).abs(),
                )
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .filter(|(_, diff)| *diff < 1.5)
            .map(|p| p.0)
    }
    pub fn seek(&mut self, newer: bool) {
        let Some((now, _)) = self.frames.back() else {
            return;
        };
        let at = self.marker.unwrap_or(*now);
        self.marker = if newer {
            self.frames
                .iter()
                .find(|f| f.0 > at)
                .map(|f| f.0)
                .filter(|t| t < now)
        } else {
            self.frames
                .iter()
                .rev()
                .find(|f| f.0 < at)
                .map(|f| f.0)
                .or(self.marker)
        };
    }
    pub fn busiest(&self) -> Option<(usize, f32)> {
        let (_, values) = self.frames.back()?;
        (0..self.count())
            .filter_map(|i| self.load(i, values).map(|v| (i, v.busy)))
            .reduce(|a, b| if a.1 >= b.1 { a } else { b })
    }
    pub fn step(&mut self, forward: bool) {
        let n = self.count();
        if n > 0 {
            self.select_tile(Some(if forward {
                (self.selected_tile().unwrap_or(n - 1) + 1) % n
            } else {
                (self.selected_tile().unwrap_or(0) + n - 1) % n
            }));
        }
    }
    pub fn toggle_expanded(&mut self) {
        if self.expanded {
            self.marker = None;
            self.expanded = false;
            return;
        }
        if self.selected.is_none() {
            self.select_tile(self.busiest().map(|p| p.0).or(Some(0)));
        }
        self.expanded = self.selected.is_some();
    }
    pub fn description(&self, i: usize) -> String {
        let mut s = format!("{} {i}", if self.physical() { "Core" } else { "CPU" });
        if let Some(map) = self.topology.as_ref().filter(|_| self.can_group()) {
            if self.physical() {
                let members = map.members(i);
                let label = if members.contains(',') { "CPUs" } else { "CPU" };
                s.push_str(&format!("  ·  {label} {members}"));
            } else if let Some(core) = map.core_for(i) {
                s.push_str(&format!("  ·  Core {core}"));
            }
        }
        s
    }
    // A load is the average over the preceding interval. Ignore gaps and
    // skip intervals whose start is outside the visible history.
    pub fn summary(&self, index: usize) -> (Option<f64>, Option<(Instant, f32)>) {
        let mut peak = None;
        let (mut sum, mut seconds) = (0., 0.);
        let mut previous = None;
        for (at, values) in &self.frames {
            let last = previous.replace(*at);
            let Some(v) = self.load(index, values) else {
                continue;
            };
            if peak.is_none_or(|(_, busy)| v.busy >= busy) {
                peak = Some((*at, v.busy));
            }
            if let Some(start) = last {
                let elapsed = at.saturating_duration_since(start).as_secs_f64();
                if (0.05..3.).contains(&elapsed) {
                    sum += f64::from(v.busy) * elapsed;
                    seconds += elapsed;
                }
            }
        }
        ((seconds > 0.).then(|| sum / seconds), peak)
    }

    pub fn cached_count(&self) -> u32 {
        if self.reload {
            0
        } else {
            self.topology.as_ref().map_or(0, |t| t.logical)
        }
    }
    pub fn receive(&mut self, at: Instant, batch: Option<Batch>) {
        if let Some(b) = batch {
            if let Some(topology) = b.topology {
                if self
                    .topology
                    .as_ref()
                    .is_some_and(|t| t.cores != topology.cores)
                {
                    self.frames.clear();
                    self.select_tile(None);
                }
                self.topology = Some(topology);
                self.reload = false;
            }
            self.push(at, Some(b.times));
        } else {
            self.push(at, None);
        }
    }
    pub fn can_group(&self) -> bool {
        self.topology.as_ref().is_some_and(|t| !t.cores.is_empty())
    }
    pub fn physical(&self) -> bool {
        self.grouped && self.can_group()
    }
    pub fn count(&self) -> usize {
        if self.physical() {
            self.topology.as_ref().unwrap().cores.len()
        } else {
            self.previous.len()
        }
    }
    pub fn selected_tile(&self) -> Option<usize> {
        if self.physical() {
            self.topology.as_ref()?.core_for(self.selected?)
        } else {
            self.selected
        }
    }
    pub fn select_tile(&mut self, index: Option<usize>) {
        self.selected = index.and_then(|i| {
            if self.physical() {
                Some(self.topology.as_ref()?.cores.get(i)?.trailing_zeros() as usize)
            } else {
                (i < self.previous.len()).then_some(i)
            }
        });
        if self.selected.is_none() {
            self.marker = None;
            self.expanded = false;
        }
    }
    pub fn load(&self, index: usize, values: &[Option<Load>]) -> Option<Load> {
        if self.physical() {
            topology::mean(*self.topology.as_ref()?.cores.get(index)?, values)
        } else {
            *values.get(index)?
        }
    }
    pub fn reset(&mut self) {
        *self = Self {
            grouped: self.grouped,
            ..Self::default()
        };
    }
    fn push(&mut self, at: Instant, sample: Option<Vec<Times>>) {
        let Some(sample) = sample else {
            self.reset();
            return;
        };
        if sample.len() != self.previous.len() {
            self.frames.clear();
            self.select_tile(None);
        }
        let valid = self.frames.back().is_some_and(|(last, _)| {
            (Duration::from_millis(50)..Duration::from_secs(3))
                .contains(&at.saturating_duration_since(*last))
        });
        while self
            .frames
            .front()
            .is_some_and(|(t, _)| at.saturating_duration_since(*t) >= Duration::from_secs(60))
        {
            self.frames.pop_front();
        }
        let loads = if valid {
            self.previous
                .iter()
                .zip(&sample)
                .map(|(&a, &b)| delta(a, b))
                .collect()
        } else {
            vec![None; sample.len()]
        };
        self.frames.push_back((at, loads));
        if self.marker.is_some_and(|t| t < self.frames[0].0) {
            self.marker = None;
        }
        self.previous = sample;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn at(idle: i64, kernel: i64, user: i64) -> Times {
        Times {
            idle,
            kernel,
            user,
            ..Default::default()
        }
    }
    #[test]
    fn switching_modes_preserves_frames_and_tracks_the_same_thread() {
        let mut h = History::default();
        let now = Instant::now();
        let batch = |masks| Batch {
            times: vec![Times::default(); 4],
            topology: Some(Box::new(Topology {
                logical: 4,
                cores: masks,
                ..Default::default()
            })),
        };
        h.receive(now, Some(batch(vec![5, 2, 8])));
        h.selected = Some(2);
        h.grouped = true;
        assert_eq!(h.selected_tile(), Some(0));
        assert_eq!(h.count(), 3);
        h.grouped = false;
        assert_eq!(h.selected_tile(), Some(2));
        h.grouped = true;
        h.select_tile(Some(1));
        assert_eq!(h.selected, Some(1));
        assert_eq!(h.frames.len(), 1);
        assert_eq!(h.cached_count(), 4);
        h.reload = true;
        assert_eq!(h.cached_count(), 0);
        h.receive(now + Duration::from_secs(1), Some(batch(vec![3, 4, 8])));
        assert_eq!(h.selected, None);
        assert_eq!(h.frames.len(), 1);
        h.reset();
        assert_eq!(h.count(), 0);
        assert!(h.grouped && !h.physical());
    }
    #[test]
    fn expansion_locks_the_busiest_cpu_until_the_user_moves() {
        let mut h = History::default();
        h.toggle_expanded();
        assert!(!h.expanded);
        let t = Instant::now();
        h.push(t, Some(vec![Times::default(); 2]));
        h.push(
            t + Duration::from_secs(1),
            Some(vec![at(10, 10, 0), at(0, 10, 0)]),
        );
        h.toggle_expanded();
        assert!(h.expanded);
        assert_eq!(h.selected_tile(), Some(1));
        h.push(
            t + Duration::from_secs(2),
            Some(vec![at(10, 20, 0), at(10, 20, 0)]),
        );
        assert_eq!(h.busiest().unwrap().0, 0);
        assert_eq!(h.selected_tile(), Some(1));
        h.toggle_expanded();
        assert_eq!(h.selected_tile(), Some(1));
        h.toggle_expanded();
        h.push(t + Duration::from_secs(3), Some(vec![Times::default()]));
        assert!(!h.expanded && h.selected.is_none());
    }
    #[test]
    fn summary_weights_time_skips_gaps_and_keeps_latest_equal_peak() {
        let t = Instant::now();
        let mut h = History::default();
        for (secs, load) in [
            (0, None),
            (1, Some(90.)),
            (3, Some(30.)),
            (8, None),
            (9, Some(90.)),
        ] {
            h.frames.push_back((
                t + Duration::from_secs(secs),
                vec![load.map(|busy| Load { busy, kernel: 0. })],
            ));
        }
        assert_eq!(
            h.summary(0),
            (Some(60.), Some((t + Duration::from_secs(9), 90.)))
        );
        assert_eq!(h.summary(1), (None, None));
    }
    #[test]
    fn marker_tracks_time_across_cpu_changes_but_expires_with_the_sample() {
        let now = Instant::now();
        let mut h = History::default();
        for n in 0..=5 {
            h.push(
                now + Duration::from_secs(n),
                Some(vec![Times::default(); 2]),
            );
        }
        h.toggle_expanded();
        h.marker = h.near(0.39);
        assert_eq!(h.marker, Some(now + Duration::from_secs(2)));
        h.step(true);
        assert_eq!(h.marker, Some(now + Duration::from_secs(2)));
        h.seek(false);
        assert_eq!(h.marker, Some(now + Duration::from_secs(1)));
        h.seek(true);
        h.push(
            now + Duration::from_secs(62),
            Some(vec![Times::default(); 2]),
        );
        assert!(h.marker.is_none());
        assert_eq!(h.near(0.5), None);
        h.seek(false);
        h.seek(true);
        assert_eq!(h.marker, None);
    }
    #[test]
    fn idle_is_excluded_from_both_traces() {
        let p = at(10, 20, 30);
        assert_eq!(
            delta(p, at(60, 90, 60)),
            Some(Load {
                busy: 50.,
                kernel: 20.
            })
        );
        assert_eq!(
            delta(p, at(20, 30, 30)),
            Some(Load {
                busy: 0.,
                kernel: 0.
            })
        );
        assert_eq!(
            delta(p, at(10, 30, 30)),
            Some(Load {
                busy: 100.,
                kernel: 100.
            })
        );
        for bad in [
            p,
            at(9, 30, 40),
            at(30, 21, 30),
            at(10, 21, 29),
            at(10, 19, 32),
        ] {
            assert!(delta(p, bad).is_none());
        }
    }
    #[test]
    fn gaps_and_topology_changes_need_a_new_baseline() {
        let mut h = History::default();
        let start = Instant::now();
        let t = |n| start + Duration::from_secs(n);
        h.push(t(0), Some(vec![Times::default(); 2]));
        h.push(t(1), Some(vec![at(1, 2, 2), at(5, 5, 0)]));
        let loads = &h.frames.back().unwrap().1;
        assert_eq!(loads[0].unwrap().busy, 75.);
        assert_eq!(loads[1].unwrap().busy, 0.);
        h.push(t(4), Some(vec![at(5, 6, 9); 2]));
        assert_eq!(h.frames.back().unwrap().1, [None, None]);
        h.selected = Some(1);
        h.push(t(5), Some(vec![at(6, 7, 10)]));
        assert_eq!(h.selected, None);
        assert_eq!(h.frames.len(), 1);
        assert_eq!(h.frames.back().unwrap().1, [None]);
        for n in 6..130 {
            h.push(t(n), Some(vec![at(0, n as i64, 0)]));
        }
        assert_eq!(h.frames.len(), 60);
        h.push(t(130), None);
        assert!(h.frames.is_empty());
        h.push(t(131), Some(vec![at(1, 250, 10)]));
        assert_eq!(h.frames.back().unwrap().1, [None]);
    }
    // Bracket the per-CPU read with two independent GetSystemTimes calls.
    // All three counters are cumulative, so no sleeps or load assumptions are needed.
    #[test]
    fn native_batch_agrees_with_aggregate_counters() {
        let before = crate::collect::SystemSample::read();
        if before.cores > 64 || unsafe { GetActiveProcessorGroupCount() } != 1 {
            return;
        }
        let raw = read(before.cores).unwrap();
        let after = crate::collect::SystemSample::read();
        let (idle0, total0) = before.cpu.unwrap();
        let (idle1, total1) = after.cpu.unwrap();
        let idle: u64 = raw.iter().map(|t| t.idle as u64).sum();
        let total: u64 = raw.iter().map(|t| (t.kernel + t.user) as u64).sum();
        assert!(
            (idle0..=idle1).contains(&idle),
            "{idle0} <= {idle} <= {idle1}"
        );
        assert!(
            (total0..=total1).contains(&total),
            "{total0} <= {total} <= {total1}"
        );
    }

    #[test]
    fn native_batch_matches_the_active_processor_count() {
        assert!(read(0).is_none() && read(65).is_none());
        let count = crate::collect::SystemSample::read().cores;
        if count <= 64 && unsafe { GetActiveProcessorGroupCount() } == 1 {
            let raw = read(count).unwrap();
            assert_eq!(raw.len(), count as usize);
            assert!(raw
                .iter()
                .all(|p| p.idle >= 0 && p.kernel >= p.idle && p.user >= 0));
        }
    }
}
