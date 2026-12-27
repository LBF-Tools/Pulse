//! Physical memory and commit come from one Windows reading. Only the
//! Memory view requests these counters, independently of process scans.
use std::collections::VecDeque;
use std::time::{Duration, Instant};
use windows_sys::Win32::System::ProcessStatus::{K32GetPerformanceInfo, PERFORMANCE_INFORMATION};

#[derive(Debug, Clone, Copy)]
pub struct Sample {
    pub total: u64,
    pub available: u64,
    pub committed: u64,
    pub limit: u64,
    pub peak: u64,
    pub cache: u64,
    pub paged: u64,
    pub nonpaged: u64,
    pub processes: u32,
    pub threads: u32,
    pub handles: u32,
}

impl Sample {
    fn from_pages(p: &PERFORMANCE_INFORMATION) -> Option<Self> {
        if p.PageSize == 0
            || p.PhysicalTotal == 0
            || p.PhysicalAvailable > p.PhysicalTotal
            || p.CommitLimit == 0
        {
            return None;
        }
        let bytes = |pages: usize| (pages as u64).checked_mul(p.PageSize as u64);
        Some(Self {
            total: bytes(p.PhysicalTotal)?,
            available: bytes(p.PhysicalAvailable)?,
            committed: bytes(p.CommitTotal)?,
            limit: bytes(p.CommitLimit)?,
            peak: bytes(p.CommitPeak)?,
            cache: bytes(p.SystemCache)?,
            paged: bytes(p.KernelPaged)?,
            nonpaged: bytes(p.KernelNonpaged)?,
            processes: p.ProcessCount,
            threads: p.ThreadCount,
            handles: p.HandleCount,
        })
    }

    pub fn read() -> Option<Self> {
        let mut p = PERFORMANCE_INFORMATION::default();
        if unsafe { K32GetPerformanceInfo(&mut p, size_of::<PERFORMANCE_INFORMATION>() as u32) }
            == 0
        {
            return None;
        }
        Self::from_pages(&p)
    }

    pub fn usage(self, commit: bool) -> (u64, u64) {
        if commit {
            (self.committed, self.limit)
        } else {
            (self.total - self.available, self.total)
        }
    }
    pub fn percent(self, commit: bool) -> f64 {
        let (used, limit) = self.usage(commit);
        used as f64 * 100. / limit as f64
    }
}

#[derive(Default)]
pub struct History {
    pub points: VecDeque<(Instant, Option<Sample>)>,
}

impl History {
    pub fn push(&mut self, at: Instant, sample: Option<Sample>) {
        while self.points.len() >= 64
            || self
                .points
                .front()
                .is_some_and(|p| at.saturating_duration_since(p.0) > Duration::from_secs(60))
        {
            self.points.pop_front();
        }
        self.points.push_back((at, sample));
    }
    pub fn latest(&self) -> Option<Sample> {
        self.points.back()?.1
    }
    pub fn graph(&self) -> impl ExactSizeIterator<Item = crate::workers::GraphPoint> + '_ {
        self.points
            .iter()
            .map(|&(at, s)| (at, s.map(|v| v.percent(false)), s.map(|v| v.percent(true))))
    }
    // Compare bytes, even if Windows has extended the commit limit. Stop at
    // the same breaks used by the chart so an outage never counts as growth.
    pub fn change(&self, commit: bool) -> Option<(i128, Duration)> {
        let &(now, last) = self.points.back()?;
        let current = last?.usage(commit).0;
        let mut start = now;
        let mut initial = current;
        for &(at, sample) in self.points.iter().rev().skip(1) {
            let Some(s) = sample else { break };
            if start.saturating_duration_since(at) >= Duration::from_secs(3) {
                break;
            }
            start = at;
            initial = s.usage(commit).0;
        }
        let elapsed = now.saturating_duration_since(start);
        (elapsed >= Duration::from_millis(500))
            .then_some((current as i128 - initial as i128, elapsed))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn pages() -> PERFORMANCE_INFORMATION {
        PERFORMANCE_INFORMATION {
            PageSize: 4096,
            PhysicalTotal: 1024,
            PhysicalAvailable: 256,
            CommitTotal: 2048,
            CommitLimit: 4096,
            CommitPeak: 4097,
            SystemCache: 320,
            KernelPaged: 20,
            KernelNonpaged: 10,
            ..Default::default()
        }
    }
    #[test]
    fn ram_and_commit_use_separate_limits_and_cache_can_overlap_available() {
        let s = Sample::from_pages(&pages()).unwrap();
        assert_eq!(s.usage(false), (3 << 20, 4 << 20));
        assert_eq!(s.usage(true), (8 << 20, 16 << 20));
        assert_eq!(s.percent(false), 75.);
        assert_eq!(s.percent(true), 50.);
        assert_eq!(s.cache, 320 * 4096);
        assert!(s.peak > s.limit);
        assert_eq!((s.paged, s.nonpaged), (81920, 40960));
    }
    #[test]
    fn invalid_or_overflowing_readings_leave_a_gap() {
        let mut p = pages();
        p.PhysicalAvailable = p.PhysicalTotal + 1;
        assert!(Sample::from_pages(&p).is_none());
        p = pages();
        p.PageSize = 0;
        assert!(Sample::from_pages(&p).is_none());
        p = pages();
        p.CommitLimit = 0;
        assert!(Sample::from_pages(&p).is_none());
        p = pages();
        p.KernelPaged = usize::MAX;
        assert!(Sample::from_pages(&p).is_none());
    }
    #[test]
    fn history_uses_each_samples_own_limit_and_expires() {
        let mut p = pages();
        let mut h = History::default();
        let now = Instant::now();
        for i in 0..=90 {
            if i == 90 {
                p.CommitLimit *= 2;
            }
            h.push(now + Duration::from_secs(i), Sample::from_pages(&p));
        }
        assert_eq!(h.points.len(), 61);
        assert_eq!(h.graph().nth(59).unwrap().2, Some(50.));
        assert_eq!(h.graph().last().unwrap().2, Some(25.));
        assert_eq!(h.change(true), Some((0, Duration::from_secs(60))));
        h.push(now + Duration::from_secs(91), None);
        assert!(h.latest().is_none());
        assert!(h.change(false).is_none());
        for _ in 0..130 {
            h.push(now + Duration::from_secs(92), None);
        }
        assert_eq!(h.points.len(), 64);
    }
    #[test]
    fn change_follows_the_latest_continuous_segment() {
        let mut h = History::default();
        let now = Instant::now();
        let mut s = Sample::from_pages(&pages()).unwrap();
        h.push(now, Some(s));
        assert!(h.change(false).is_none());
        s.available += 4096;
        s.committed += 8192;
        h.push(now + Duration::from_secs(1), Some(s));
        assert_eq!(h.change(false), Some((-4096, Duration::from_secs(1))));
        assert_eq!(h.change(true), Some((8192, Duration::from_secs(1))));
        h.push(now + Duration::from_secs(2), None);
        h.push(now + Duration::from_secs(3), Some(s));
        assert!(h.change(true).is_none());
        h.push(now + Duration::from_secs(6), Some(s));
        assert!(h.change(true).is_none());
        h.push(now + Duration::from_secs(7), Some(s));
        assert_eq!(h.change(true), Some((0, Duration::from_secs(1))));
    }
    #[test]
    fn live_memory_totals_match_windows() {
        let sample = Sample::read().expect("Windows performance counters");
        let (_, total) = crate::collect::SystemSample::read().ram.unwrap();
        assert_eq!(sample.total, total);
        assert!(sample.processes > 0 && sample.threads >= sample.processes && sample.handles > 0);
    }
}
