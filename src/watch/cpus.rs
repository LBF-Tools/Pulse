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
    pub reload: bool,
    pub frames: VecDeque<(Instant, Vec<Option<Load>>)>,
}
impl History {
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
                    self.selected = None;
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
            self.selected = None;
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
