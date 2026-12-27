//! Read one verified process or aggregate system counters without enumerating processes.
pub mod cpus;
pub mod group;
pub mod memory;
mod timeline;
pub mod traffic;
use crate::{collect, model::Key};
use std::time::{Duration, Instant};
use windows_sys::Win32::{
    Foundation::{WAIT_OBJECT_0, WAIT_TIMEOUT},
    System::{ProcessStatus::*, Threading::*},
};

#[derive(Clone, Copy, Debug)]
pub struct Reading {
    pub at: Instant,
    pub ticks: u64,
    pub working: u64,
    pub private: u64,
    pub handles: Option<u32>,
    cores: u32,
}

pub fn read(key: Key) -> Result<Reading, &'static str> {
    let h = collect::open(key.pid, PROCESS_SYNCHRONIZE).ok_or("Process exited or access denied")?;
    let (born, ticks) = collect::times(&h).ok_or("Process time unavailable")?;
    if born == 0 || key.born != born {
        return Err("Process changed or exited");
    }
    let at = Instant::now();
    let mut handles = 0;
    let mut m = PROCESS_MEMORY_COUNTERS_EX {
        cb: size_of::<PROCESS_MEMORY_COUNTERS_EX>() as u32,
        ..Default::default()
    };
    // Query and check liveness on the same handle throughout. Even if Windows
    // reuses the PID, a later read must pass the creation-time check again.
    unsafe {
        let memory_ok = K32GetProcessMemoryInfo(h.0, (&raw mut m).cast(), m.cb);
        let handles = (GetProcessHandleCount(h.0, &mut handles) != 0).then_some(handles);
        match WaitForSingleObject(h.0, 0) {
            WAIT_OBJECT_0 => return Err("Process exited"),
            WAIT_TIMEOUT => {}
            _ => return Err("Process state unavailable"),
        }
        if memory_ok == 0 {
            return Err("Process memory unavailable");
        }
        Ok(Reading {
            at,
            ticks,
            working: m.WorkingSetSize as u64,
            private: m.PrivateUsage as u64,
            handles,
            cores: GetActiveProcessorCount(ALL_PROCESSOR_GROUPS),
        })
    }
}

#[derive(Default)]
pub struct History {
    pub points: Vec<(Reading, Option<f64>)>,
}
impl History {
    pub fn push(&mut self, sample: Reading) {
        let cpu = self.points.last().and_then(|(prev, _)| {
            let dt = sample.at.saturating_duration_since(prev.at);
            if dt < Duration::from_millis(50)
                || dt >= Duration::from_secs(3)
                || sample.cores == 0
                || sample.cores != prev.cores
            {
                return None;
            }
            let ticks = sample.ticks.checked_sub(prev.ticks)?;
            Some((ticks as f64 / 100_000. / dt.as_secs_f64() / sample.cores as f64).min(100.))
        });
        self.points
            .retain(|(r, _)| sample.at.saturating_duration_since(r.at) < Duration::from_secs(60));
        self.points.push((sample, cpu));
    }
}
#[derive(Default)]
pub struct SystemHistory {
    pub points: Vec<crate::workers::GraphPoint>,
    pub latest: Option<collect::SystemSample>,
    pub processors: Option<Box<cpus::History>>,
    pub kernel: bool,
    pub traffic: Option<Box<traffic::History>>,
    pub memory: Option<Box<memory::History>>,
}

impl SystemHistory {
    pub fn push(&mut self, at: Instant, sample: collect::SystemSample) {
        let cpu = self.points.last().and_then(|&(last, _, _)| {
            let prev = self.latest?;
            let elapsed = at.saturating_duration_since(last);
            if elapsed < Duration::from_millis(50)
                || elapsed >= Duration::from_secs(3)
                || sample.cores == 0
                || prev.cores != sample.cores
            {
                return None;
            }
            crate::model::busy_percent(prev.cpu?, sample.cpu?)
        });
        self.points
            .retain(|&(t, _, _)| at.saturating_duration_since(t) < Duration::from_secs(60));
        self.points
            .push((at, cpu, crate::workers::memory_percent(sample.ram)));
        self.latest = Some(sample);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn system_history_excludes_gaps_resets_and_missing_counters() {
        let start = Instant::now();
        let mut history = SystemHistory::default();
        let mut add = |s, cores, cpu, ram| {
            history.push(
                start + Duration::from_secs(s),
                collect::SystemSample { cores, cpu, ram },
            );
            let &(_, cpu, memory) = history.points.last().unwrap();
            (cpu, memory)
        };
        assert_eq!(add(0, 4, Some((20, 100)), Some((1, 4))), (None, Some(75.)));
        assert_eq!(add(1, 4, Some((40, 200)), None), (Some(80.), None));
        assert_eq!(add(2, 4, None, Some((2, 4))), (None, Some(50.)));
        assert_eq!(add(3, 4, Some((70, 400)), Some((8, 4))), (None, None));
        assert_eq!(add(4, 4, Some((1, 2)), None), (None, None));
        assert_eq!(add(5, 8, Some((10, 100)), None), (None, None));
        assert_eq!(add(8, 8, Some((20, 200)), None), (None, None));
        assert_eq!(add(68, 8, Some((80, 600)), None), (None, None));
        assert_eq!(history.points.len(), 1);
    }

    #[test]
    fn watch_uses_elapsed_time_and_drops_gaps_and_old_samples() {
        let start = Instant::now();
        let mut h = History::default();
        let mut add = |ms, ticks| {
            h.push(Reading {
                at: start + Duration::from_millis(ms),
                ticks,
                cores: 4,
                working: 0,
                private: 0,
                handles: None,
            });
            h.points.last().unwrap().1
        };
        assert_eq!(add(0, 0), None);
        assert_eq!(add(500, 5_000_000), Some(25.));
        assert_eq!(add(1500, 2), None);
        assert_eq!(add(5000, 4), None);
        assert_eq!(add(65000, 10), None);
        assert_eq!(h.points.len(), 1);
    }
    #[test]
    fn watch_rejects_reused_or_unknown_identity() {
        let pid = std::process::id();
        let born = collect::times(&collect::open(pid, 0).unwrap()).unwrap().0;
        let sample = read(Key { pid, born }).unwrap();
        assert!(sample.working > 0 && sample.private > 0);
        assert!(read(Key {
            pid,
            born: born + 1
        })
        .is_err());
        assert!(read(Key { pid, born: 0 }).is_err());
    }
}
