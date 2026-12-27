use super::*;
use crate::model::busy_percent;

const SETTLE: Duration = Duration::from_secs(6);
const QUIET_START: Duration = Duration::from_secs(3);
const FOLLOW_UP: Duration = Duration::from_secs(2);
const MAX_GAP: Duration = Duration::from_secs(5);
// Leave one second of scheduling headroom before the 8 s delta cutoff.
const EXTENDED: Duration = Duration::from_secs(7);
const HEAVY: Duration = Duration::from_millis(15);
const JUMP: f64 = 12.;
// A wavering load must not keep an unattended window doing a full scan
// every second. Allow an initial burst, then earn one scan per three seconds.
const REFILL: Duration = Duration::from_secs(3);
const CAPACITY: Duration = Duration::from_secs(6);
// Wall time is already available on every successful snapshot. Use the
// median so a single allocation, preemption or slow query cannot set the pace.
const COSTLY: Duration = Duration::from_millis(5);
const VERY_COSTLY: Duration = Duration::from_millis(10);
const STABLE_FOR: Duration = Duration::from_secs(8);
const STABLE_RANGE: f64 = 8.;

// Track the whole range rather than consecutive differences so a gradual
// climb cannot masquerade as a steady workload.
struct HighLoad {
    since: Instant,
    min: f64,
    max: f64,
}

#[derive(Clone, Copy)]
pub struct Reading {
    pub cpu: (u64, u64),
    pub available: u64,
}

// Probe once per second even when full process snapshots are spaced out.
// The probe and the visible CPU deltas must never share a baseline.
pub(super) struct Adaptive {
    previous: Option<Reading>,
    pub(super) load: Option<f64>,
    active_until: Instant,
    quiet_at: Option<Instant>,
    recovery_limit: Option<f64>,
    high: Option<HighLoad>,
    pub slow: bool,
    costs: [Duration; 3],
    startup: Option<Instant>,
    budget_at: Instant,
    credit: Duration,
    pub seconds: u64,
}
impl Adaptive {
    pub fn new(now: Instant) -> Self {
        Self {
            previous: None,
            load: None,
            active_until: now + SETTLE,
            quiet_at: Some(now + QUIET_START),
            recovery_limit: None,
            high: None,
            slow: false,
            costs: [Duration::ZERO; 3],
            startup: Some(now + QUIET_START),
            budget_at: now + SETTLE,
            credit: CAPACITY,
            seconds: 1,
        }
    }
    pub fn record_scan(&mut self, elapsed: Duration) {
        self.costs.rotate_left(1);
        self.costs[2] = elapsed;
    }
    fn scan_cost(&self) -> Duration {
        let [a, b, c] = self.costs;
        a.min(b).max(a.max(b).min(c))
    }
    fn max_gap(&self) -> Duration {
        if self.scan_cost() >= HEAVY {
            EXTENDED
        } else {
            MAX_GAP
        }
    }
    // Keep fast readings during sustained input, but avoid paying for six
    // scans after an isolated click on a machine with costly process queries.
    // Never cut short an existing F5, startup or missing-counter grace period.
    pub fn interact(&mut self, now: Instant) {
        let until = self.active_until;
        self.wake(now);
        if self.scan_cost() >= COSTLY {
            self.active_until = until.max(now + FOLLOW_UP);
            self.budget_at = self.active_until;
        }
    }
    pub fn wake(&mut self, now: Instant) {
        self.startup = None;
        self.quiet_at = None;
        self.recovery_limit = None;
        self.high = None;
        self.active_until = now + SETTLE;
        self.budget_at = self.active_until;
        self.credit = CAPACITY;
        self.seconds = 1;
        self.slow = false;
    }
    // Apply the budget after updating the one-second activity model, so
    // suppressed scans still contribute to the graph and pressure detection.
    pub fn sample(
        &mut self,
        now: Instant,
        last: Option<Instant>,
        reading: Option<Reading>,
    ) -> bool {
        let before = self.load;
        let drop = self
            .previous
            .zip(reading)
            .map_or(0, |(a, b)| a.available.saturating_sub(b.available));
        let requested = self.collect(now, last, reading);
        let urgent = drop >= 1024 * 1024 * 1024
            || before
                .zip(self.load)
                .is_some_and(|(a, b)| b - a >= 25. || (a < 85. && b >= 85.));
        let max_gap = self.max_gap();
        let gap = last.map_or(max_gap, |t| now.saturating_duration_since(t));
        let announced = Duration::from_secs(self.seconds);
        // A quiet transition may have been suppressed by the budget on
        // the preceding probe. Publish by the promised deadline regardless.
        if !requested && !urgent && gap < announced {
            return false;
        }
        let cost = self.scan_cost();
        let costly = cost >= COSTLY;
        let refill = if cost >= VERY_COSTLY { max_gap } else { REFILL };
        // An unattended launch can finish warming up early. Explicit input,
        // missing data and F5 always get the full six seconds via wake().
        if let Some(at) = self.startup {
            if now >= self.budget_at {
                self.startup = None;
            } else if costly && now >= at {
                self.startup = None;
                self.budget_at = now;
            }
        }
        if now >= self.budget_at {
            let capacity = if costly { refill } else { CAPACITY };
            self.credit = (self.credit + now.duration_since(self.budget_at)).min(capacity);
            self.budget_at = now;
            // Honor the previous sample's advertised pace if the cost just
            // increased. The next publication can announce a longer interval.
            if self.credit < refill && !urgent && gap < refill.min(announced) {
                return false;
            }
            // A quiet full-interval scan leaves credit for a sudden spike.
            // Sustained pressure spends credit even at the longest interval.
            if gap < max_gap || (costly && !self.slow) {
                self.credit = self.credit.saturating_sub(refill);
            }
        }
        self.seconds = if self.slow {
            max_gap.as_secs()
        } else if now >= self.budget_at && self.credit < refill {
            refill.as_secs()
        } else {
            1
        };
        true
    }
    fn collect(&mut self, now: Instant, last: Option<Instant>, reading: Option<Reading>) -> bool {
        let old = std::mem::replace(&mut self.previous, reading);
        // The first valid probe establishes a baseline. Missing readings
        // and any interaction cancel the shorter warm-up for this session.
        if old.is_none() && reading.is_some() && self.quiet_at.is_some() {
            self.active_until = now + SETTLE;
            self.quiet_at = Some(now + QUIET_START);
            return true;
        }
        let Some((prev, current)) = old.zip(reading) else {
            self.load = None;
            self.wake(now);
            return true;
        };
        let Some(load) = busy_percent(prev.cpu, current.cpu) else {
            self.load = None;
            self.wake(now);
            return true;
        };
        let before = self.load.replace(load);
        let recovered = self
            .recovery_limit
            .take()
            .is_some_and(|limit| load <= limit);
        let memory_pressure = prev.available.saturating_sub(current.available) >= 256 * 1024 * 1024;
        let leaving_high = self.slow && self.high.is_some() && load < 60.;
        let steady = if load < 60. || memory_pressure {
            self.high = None;
            false
        } else {
            let fresh = || HighLoad {
                since: now,
                min: load,
                max: load,
            };
            let band = self.high.get_or_insert_with(fresh);
            band.min = band.min.min(load);
            band.max = band.max.max(load);
            if band.max - band.min > STABLE_RANGE {
                *band = fresh();
            }
            now.saturating_duration_since(band.since) >= STABLE_FOR
        };
        let pressure = memory_pressure || leaving_high || (load >= 60. && !steady);
        let jump = before.is_some_and(|v| load - v >= JUMP);
        if pressure || jump || load >= 15. {
            self.quiet_at = None;
        } else if self.quiet_at.is_some_and(|at| now >= at) {
            self.quiet_at = None;
            self.active_until = now;
        }
        if pressure || jump {
            // Only an isolated, moderate jump from slow mode is eligible.
            // Any input, F5, new spike or missing counter cancels recovery.
            if self.slow && !pressure {
                self.recovery_limit = before.map(|v| v + JUMP / 2.);
            }
            self.active_until = self.active_until.max(now + FOLLOW_UP);
            self.slow = false;
        } else if recovered {
            // The transition itself still publishes this follow-up scan.
            self.active_until = now;
        }
        let entering = !self.slow && now >= self.active_until;
        self.slow = now >= self.active_until;
        // Publish one complete reading on each transition, including the
        // very first slow tick. Thereafter skip only the intervening ones.
        !self.slow
            || entering
            || last.is_none_or(|t| now.saturating_duration_since(t) >= self.max_gap())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(i: u64) -> Reading {
        Reading {
            cpu: (i * 80, i * 100),
            available: 1024 * 1024 * 1024,
        }
    }
    fn quiet(t: Instant) -> Adaptive {
        let mut a = Adaptive::new(t);
        for i in 0..=6 {
            let at = t + Duration::from_secs(i);
            assert!(a.collect(at, at.checked_sub(Duration::from_secs(1)), Some(sample(i))));
            assert_eq!(a.slow, i == 6);
        }
        a
    }
    #[test]
    fn quiet_launch_keeps_probes_and_preserves_input_grace() {
        let t = Instant::now();
        for case in 0..6 {
            let mut a = Adaptive::new(t);
            let mut last = None;
            let mut scans = vec![];
            let mut idle = 0;
            for i in 0..=13 {
                let now = t + Duration::from_secs(i);
                if case == 1 && i == 2 {
                    a.wake(now);
                }
                let load = match (case, i) {
                    (2, 2) => 15,
                    (3, 2) => 14,
                    (_, 1) => 1,
                    _ => 4,
                };
                if i > 0 {
                    idle += 100 - load;
                }
                let mut reading = Reading {
                    cpu: (idle, i * 100),
                    ..sample(i)
                };
                if case == 4 && i == 2 {
                    reading.available /= 2;
                }
                if a.collect(now, last, (!(case == 5 && i == 2)).then_some(reading)) {
                    scans.push(i);
                    last = Some(now);
                }
                assert!(now.duration_since(last.unwrap()) < a.max_gap());
            }
            if case == 0 {
                assert_eq!(scans, [0, 1, 2, 3, 8, 13]);
            } else {
                assert!(scans.starts_with(&[0, 1, 2, 3, 4, 5, 6]));
            }
            if case == 1 {
                assert!(scans.contains(&8));
            }
        }
    }
    #[test]
    fn quiet_skips_only_four_then_collects() {
        let t = Instant::now();
        let mut a = quiet(t);
        for i in 7..=11 {
            assert_eq!(
                a.collect(
                    t + Duration::from_secs(i),
                    Some(t + SETTLE),
                    Some(sample(i))
                ),
                i == 11
            );
        }
        assert!(a.slow);
    }
    #[test]
    fn spikes_and_missing_counters_wake_on_next_probe() {
        let t = Instant::now();
        for reading in [
            Some(Reading {
                cpu: (540, 700),
                ..sample(7)
            }),
            Some(Reading {
                available: 700 * 1024 * 1024,
                ..sample(7)
            }),
            None,
            Some(sample(6)),
        ] {
            let mut a = quiet(t);
            assert!(a.collect(t + Duration::from_secs(7), Some(t + SETTLE), reading));
            assert!(!a.slow);
        }
    }
    #[test]
    fn interaction_restarts_grace_period() {
        let t = Instant::now();
        let mut a = quiet(t);
        a.wake(t + Duration::from_secs(7));
        for i in 7..13 {
            assert!(a.collect(
                t + Duration::from_secs(i),
                Some(t + SETTLE),
                Some(sample(i))
            ));
            assert!(!a.slow);
        }
    }
    #[test]
    fn isolated_input_refreshes_immediately_then_settles_by_measured_cost() {
        for (ms, expected) in [(4, 6), (5, 2), (10, 2)] {
            let t = Instant::now();
            let mut a = quiet(t);
            let mut last = Some(t + SETTLE);
            for _ in 0..3 {
                a.record_scan(Duration::from_millis(ms));
            }
            a.interact(t + Duration::from_secs(8));
            let mut scans = Vec::new();
            for i in 8..=8 + expected + 5 {
                let now = t + Duration::from_secs(i);
                if a.sample(now, last, Some(sample(i))) {
                    scans.push(i - 8);
                    last = Some(now);
                }
                if i < 8 + expected {
                    assert_eq!(a.seconds, 1);
                } else {
                    assert_eq!(a.seconds, 5);
                }
            }
            assert_eq!(
                scans,
                (0..=expected).chain([expected + 5]).collect::<Vec<_>>()
            );
        }
    }

    #[test]
    fn ordinary_input_preserves_refresh_grace_and_continuous_interaction() {
        let t = Instant::now();
        let mut a = quiet(t);
        a.record_scan(VERY_COSTLY);
        a.record_scan(VERY_COSTLY);
        let mut last = Some(t + SETTLE);
        for i in 7..=22 {
            let now = t + Duration::from_secs(i);
            if i == 7 {
                a.wake(now);
            } else if i == 8 || i >= 13 {
                a.interact(now);
            }
            assert!(a.sample(now, last, Some(sample(i))));
            assert_eq!(a.seconds, 1);
            last = Some(now);
        }
    }

    #[test]
    fn stable_high_load_backs_off_but_still_checks_every_second() {
        let t = Instant::now();
        let mut a = Adaptive::new(t);
        let mut last = None;
        let mut scans = vec![];
        for i in 0..=60 {
            let now = t + Duration::from_secs(i);
            let r = Reading {
                cpu: (i * 30, i * 100),
                ..sample(i)
            };
            if a.collect(now, last, Some(r)) {
                scans.push(i);
                last = Some(now);
            }
            assert!(now.duration_since(last.unwrap()) < a.max_gap());
        }
        assert_eq!(
            scans,
            (0..=10).chain((15..=60).step_by(5)).collect::<Vec<_>>()
        );
        assert!(a.slow);
    }

    #[test]
    fn stable_high_load_reacts_to_changes_and_memory_pressure() {
        let t = Instant::now();
        for (next, mem) in [(79, 1024), (61, 1024), (59, 1024), (70, 768)] {
            let mut a = Adaptive::new(t);
            let mut last = None;
            let mut idle = 0;
            for i in 0..=12 {
                let now = t + Duration::from_secs(i);
                if i > 0 {
                    idle += if i == 12 { 100 - next } else { 30 };
                }
                let reading = Reading {
                    cpu: (idle, 100 * i),
                    available: if i == 12 {
                        mem * 1024 * 1024
                    } else {
                        1024 * 1024 * 1024
                    },
                };
                let scan = a.collect(now, last, Some(reading));
                if scan {
                    last = Some(now);
                }
                if i == 11 {
                    assert!(a.slow && !scan);
                }
                if i == 12 {
                    assert!(!a.slow && scan);
                }
            }
        }
    }

    #[test]
    fn varying_high_load_keeps_requesting_full_scans() {
        let t = Instant::now();
        let mut a = Adaptive::new(t);
        let mut idle = 0;
        for i in 0..40 {
            if i > 0 {
                idle += 35 - (i % 10) * 3;
            }
            let r = Reading {
                cpu: (idle, i * 100),
                ..sample(i)
            };
            assert!(a.collect(t + Duration::from_secs(i), Some(t), Some(r)));
            assert!(!a.slow);
        }
    }

    #[test]
    fn recovered_spike_gets_a_follow_up_and_returns_to_slow_mode() {
        let t = Instant::now();
        let mut a = quiet(t);
        let mut last = t + SETTLE;
        let mut scans = Vec::new();
        for i in 7..=14 {
            let now = t + Duration::from_secs(i);
            let reading = Reading {
                cpu: (i * 80 - 20, i * 100),
                ..sample(i)
            };
            if a.collect(now, Some(last), Some(reading)) {
                scans.push(i);
                last = now;
            }
        }
        assert_eq!(scans, [7, 8, 13]);
    }

    #[test]
    fn recovery_never_shortens_input_or_sustained_load() {
        let t = Instant::now();
        for (load, available, input, expected_slow) in [
            (26, sample(8).available, false, true),
            (27, sample(8).available, false, false),
            (40, sample(8).available, false, false),
            (65, sample(8).available, false, false),
            (20, 600 * 1024 * 1024, false, false),
            (20, sample(8).available, true, false),
        ] {
            let mut a = quiet(t);
            let spike = t + Duration::from_secs(7);
            let r = Reading {
                cpu: (540, 700),
                ..sample(7)
            };
            assert!(a.collect(spike, Some(t + SETTLE), Some(r)));
            if input {
                a.wake(spike + Duration::from_millis(500));
            }
            let next = Reading {
                cpu: (640 - load, 800),
                available,
            };
            assert!(a.collect(spike + Duration::from_secs(1), Some(spike), Some(next)));
            assert_eq!(a.slow, expected_slow);
        }
    }

    #[test]
    fn high_cpu_and_memory_pressure_keep_both_follow_ups() {
        let t = Instant::now();
        for (idle, available) in [(520, sample(7).available), (540, 768 * 1024 * 1024)] {
            let mut a = quiet(t);
            let mut last = t + SETTLE;
            for i in 0..=2 {
                let now = t + Duration::from_secs(7 + i);
                let r = Reading {
                    cpu: (idle + i * 80, 700 + i * 100),
                    available,
                };
                assert!(a.collect(now, Some(last), Some(r)));
                assert_eq!(a.slow, i == 2);
                last = now;
            }
        }
    }

    #[test]
    fn spike_cannot_shorten_the_interaction_window() {
        let t = Instant::now();
        let mut a = quiet(t);
        a.wake(t + Duration::from_secs(7));
        for i in 7..=13 {
            let now = t + Duration::from_secs(i);
            let reading = Reading {
                cpu: (i * 80 - 20, i * 100),
                ..sample(i)
            };
            assert!(a.collect(now, now.checked_sub(Duration::from_secs(1)), Some(reading)));
            assert_eq!(a.slow, i == 13);
        }
    }

    #[test]
    fn noisy_load_limits_queries_but_never_skips_an_interaction_or_emergency() {
        let start = Instant::now();
        let mut a = Adaptive::new(start);
        let mut last = None;
        let mut idle = 0;
        let mut scans = vec![];
        for i in 0..=60 {
            let at = start + Duration::from_secs(i);
            if i > 0 {
                idle += if i % 2 == 0 { 30 } else { 19 };
            }
            let reading = Reading {
                cpu: (idle, 100 * i),
                available: 4 << 30,
            };
            if a.sample(at, last, Some(reading)) {
                last = Some(at);
                scans.push(i);
            }
            assert!(at.duration_since(last.unwrap()) < REFILL);
        }
        assert!(scans.len() <= 26);
        assert_eq!(a.seconds, 3);
        let at = start + Duration::from_secs(61);
        assert!(a.sample(
            at,
            last,
            Some(Reading {
                cpu: (idle + 1, 6100),
                available: 4 << 30
            })
        ));
        assert!(a.sample(
            at + Duration::from_secs(1),
            Some(at),
            Some(Reading {
                cpu: (idle + 15, 6200),
                available: 2 << 30
            })
        ));
        a.wake(at + Duration::from_secs(1));
        assert_eq!(a.seconds, 1);
        assert!(a.sample(
            at + Duration::from_secs(2),
            Some(at + Duration::from_secs(1)),
            Some(Reading {
                cpu: (idle + 32, 6300),
                available: 2 << 30
            })
        ));
    }

    #[test]
    fn quiet_budget_keeps_five_second_gap_and_first_spike() {
        let t = Instant::now();
        let mut a = Adaptive::new(t);
        let mut last = None;
        let mut scans = vec![];
        for i in 0..=17 {
            let now = t + Duration::from_secs(i);
            let mut r = sample(i);
            if i == 17 {
                r.cpu.0 -= 12;
            }
            if a.sample(now, last, Some(r)) {
                scans.push(i);
                last = Some(now);
            }
        }
        assert_eq!(scans, [0, 1, 2, 3, 4, 5, 6, 11, 16, 17]);
        assert_eq!(a.seconds, 1);
    }

    #[test]
    fn one_slow_scan_does_not_change_the_budget_and_fast_scans_restore_it() {
        let mut a = Adaptive::new(Instant::now());
        for (elapsed, expected) in [(50, 0), (1, 1), (2, 2), (10, 2), (12, 10), (4, 10), (2, 4)] {
            a.record_scan(Duration::from_millis(elapsed));
            assert_eq!(a.scan_cost(), Duration::from_millis(expected));
        }
    }

    fn noisy(i: u64) -> Reading {
        // Alternate 70% and 81% load without hitting the emergency threshold.
        Reading {
            cpu: (i / 2 * 49 + i % 2 * 19, 100 * i),
            available: 4 << 30,
        }
    }

    #[test]
    fn expensive_queries_back_off_only_when_unattended() {
        let start = Instant::now();
        for (cost, target) in [(4, 1), (5, 3), (9, 3), (10, 5), (14, 5), (15, 7), (30, 7)] {
            let mut a = Adaptive::new(start);
            let mut last = None;
            let mut scans = Vec::new();
            for i in 0..=60 {
                let now = start + Duration::from_secs(i);
                let announced = a.seconds;
                if a.sample(now, last, Some(noisy(i))) {
                    a.record_scan(Duration::from_millis(cost));
                    last = Some(now);
                    scans.push(i);
                } else {
                    assert!(now.duration_since(last.unwrap()).as_secs() < announced);
                }
                if i == 3 {
                    assert_eq!(a.seconds, target);
                }
                assert_eq!(a.previous.unwrap().cpu, noisy(i).cpu);
            }
            assert!(scans.starts_with(&[0, 1, 2, 3]));
            if target == 1 {
                assert!(scans.starts_with(&[0, 1, 2, 3, 4, 5, 6, 7]));
            } else {
                assert!(scans[3..].windows(2).all(|s| s[1] - s[0] == target));
            }
            a.wake(start + Duration::from_secs(61));
            for i in 61..67 {
                let now = start + Duration::from_secs(i);
                assert!(a.sample(now, last, Some(noisy(i))));
                assert_eq!(a.seconds, 1);
                last = Some(now);
            }
        }
    }

    #[test]
    fn heavy_scans_keep_deadlines_and_recover() {
        let start = Instant::now();
        let mut a = Adaptive::new(start);
        let mut last = None;
        let mut scans = Vec::new();
        for i in 0..=27 {
            let now = start + Duration::from_secs(i);
            if a.sample(now, last, Some(sample(i))) {
                last = Some(now);
                scans.push(i);
                a.record_scan(if (3..=13).contains(&i) {
                    HEAVY
                } else {
                    VERY_COSTLY
                });
            }
        }
        // The second slow measurement cannot delay a promised 5 s scan.
        // Two cheaper measurements retire the longer interval immediately.
        assert_eq!(scans, [0, 1, 2, 3, 8, 13, 20, 27]);
        assert_eq!(a.max_gap(), MAX_GAP);
        a.record_scan(HEAVY);
        a.record_scan(HEAVY);
        a.interact(start + Duration::from_secs(28));
        assert!(a.sample(start + Duration::from_secs(28), last, Some(sample(28))));
        assert_eq!(a.seconds, 1);
    }

    #[test]
    fn expensive_budget_preserves_emergencies_and_missing_readings() {
        let start = Instant::now();
        for case in 0..10 {
            let cost = if case < 5 { VERY_COSTLY } else { HEAVY };
            let case = case % 5;
            let mut a = Adaptive::new(start);
            let mut last = None;
            for i in 0..=3 {
                let now = start + Duration::from_secs(i);
                assert!(a.sample(now, last, Some(sample(i))));
                a.record_scan(cost);
                last = Some(now);
            }
            assert_eq!(a.seconds, a.max_gap().as_secs());
            let mut r = sample(4);
            match case {
                0 => r.cpu.0 -= 25,
                1 => r.available = 0,
                2 => r = sample(3),
                3 => (),
                _ => a.wake(start + Duration::from_millis(3900)),
            }
            assert!(a.sample(
                start + Duration::from_secs(4),
                last,
                (case != 3).then_some(r)
            ));
            if case >= 2 {
                assert_eq!(a.seconds, 1);
            }
        }
    }

    #[test]
    fn crossing_85_percent_even_inside_a_stable_band_triggers_a_scan() {
        let start = Instant::now();
        let mut a = Adaptive::new(start);
        let mut last = None;
        for i in 0..=11 {
            let now = start + Duration::from_secs(i);
            let r = Reading {
                cpu: (i * 16 - u64::from(i == 11), 100 * i),
                ..sample(i)
            };
            let due = a.sample(now, last, Some(r));
            if i == 11 {
                assert!(due);
            }
            if due {
                a.record_scan(VERY_COSTLY);
                last = Some(now);
            }
        }
    }

    // Use tools/record-load.ps1 first. Run all policies against the same
    // counter sequence with no desktop or wall-clock dependency during replay.
    #[test]
    #[ignore]
    fn replay_load() {
        let path = std::env::var_os("PULSE_LOAD_TRACE")
            .unwrap_or_else(|| "artifacts/system-load.txt".into());
        let data = std::fs::read_to_string(path).expect("run tools/record-load.ps1 first");
        let trace: Vec<_> = data
            .lines()
            .map(|line| {
                let fields: Vec<u64> = line
                    .split_whitespace()
                    .map(|x| x.parse().unwrap())
                    .collect();
                let [idle, total, available] = fields[..] else {
                    panic!("expected three aggregate counters")
                };
                Reading {
                    cpu: (idle, total),
                    available,
                }
            })
            .collect();
        assert!(trace.len() > 6);
        let start = Instant::now();
        // Compare isolated navigation keys with the original six-second
        // wake on identical probes. Full scans include the initial reading.
        for ms in [4, 5, 10, 20] {
            let replay = |short: bool| {
                let mut a = Adaptive::new(start);
                let mut last = None;
                let mut scans = 0;
                for (i, &r) in trace.iter().enumerate() {
                    let now = start + Duration::from_secs(i as u64);
                    let input = i > 0 && i % 7 == 0;
                    if input {
                        if short {
                            a.interact(now);
                        } else {
                            a.wake(now);
                        }
                    }
                    let due = a.sample(now, last, Some(r));
                    assert!(!input || due);
                    if due {
                        scans += 1;
                        a.record_scan(Duration::from_millis(ms));
                        last = Some(now);
                    }
                    assert!(now.duration_since(last.unwrap()) < a.max_gap());
                }
                scans
            };
            eprintln!(
                "input every 7 s, {ms} ms scan: {} old, {} new full scans",
                replay(false),
                replay(true)
            );
        }
        for scan_ms in [None, Some(0), Some(5), Some(10), Some(20)] {
            let mut a = Adaptive::new(start);
            let mut last = None;
            let mut scans = 0;
            for (i, &r) in trace.iter().enumerate() {
                let now = start + Duration::from_secs(i as u64);
                let due = if scan_ms.is_some() {
                    a.sample(now, last, Some(r))
                } else {
                    a.collect(now, last, Some(r))
                };
                if due {
                    scans += 1;
                    if let Some(ms) = scan_ms {
                        a.record_scan(Duration::from_millis(ms));
                    }
                    last = Some(now);
                }
                assert!(now.duration_since(last.unwrap()) < a.max_gap());
            }
            eprintln!(
                "simulated scan ms = {scan_ms:?}: {scans} scans across {} probes",
                trace.len()
            );
        }
    }
    #[test]
    fn quiet_minute_limits_scans_and_reacts_to_an_intervening_spike() {
        let t = Instant::now();
        let mut policy = quiet(t);
        let mut last = t + SETTLE;
        let mut scans = vec![];
        for i in 7..=66 {
            let now = t + Duration::from_secs(i);
            if policy.collect(now, Some(last), Some(sample(i))) {
                scans.push(i);
                last = now;
            }
        }
        assert_eq!(scans, (11..=66).step_by(5).collect::<Vec<_>>());
        // Exactly 12 percentage points above the previous 20% reading.
        let spike = Reading {
            cpu: (66 * 80 + 68, 6700),
            ..sample(67)
        };
        assert!(policy.collect(t + Duration::from_secs(67), Some(last), Some(spike)));
        assert!(!policy.slow);
    }
}
