use super::Row;

/// Session-only, per-process limits. Compare raw counters before display rounding.
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct Limits {
    pub cpu: Option<u8>,
    pub memory_mib: Option<u32>,
}

impl Limits {
    pub fn enabled(self) -> bool {
        self.cpu.is_some() || self.memory_mib.is_some()
    }

    pub fn cpu_hit(self, row: &Row) -> bool {
        self.cpu
            .zip(row.cpu)
            .is_some_and(|(limit, v)| v >= f64::from(limit))
    }

    pub fn memory_hit(self, row: &Row) -> bool {
        self.memory_mib
            .zip(row.memory)
            .is_some_and(|(limit, v)| v >= u64::from(limit) << 20)
    }

    pub fn matches(self, row: &Row) -> bool {
        self.cpu_hit(row) || self.memory_hit(row)
    }

    pub fn count(self, rows: &[Row]) -> usize {
        if !self.enabled() {
            return 0;
        }
        rows.iter().filter(|row| self.matches(row)).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_boundaries_missing_readings_and_overlapping_limits() {
        let limits = Limits {
            cpu: Some(5),
            memory_mib: Some(4096),
        };
        let mut r = Row::default();
        assert!(!limits.matches(&r));
        r.cpu = Some(4.999);
        r.memory = Some((1_u64 << 32) - 1);
        assert!(!limits.matches(&r));
        r.cpu = Some(5.);
        assert!(limits.cpu_hit(&r));
        assert!(!limits.memory_hit(&r));
        r.memory = Some(1_u64 << 32);
        assert_eq!(limits.count(std::slice::from_ref(&r)), 1);
        r.cpu = None;
        assert!(limits.matches(&r));
        assert!(!Limits::default().matches(&r));
        assert_eq!(Limits::default().count(&[r]), 0);
    }
}
