use super::*;

pub const LEVELS: [(u32, &str); 5] = [
    (IDLE_PRIORITY_CLASS, "Low"),
    (BELOW_NORMAL_PRIORITY_CLASS, "Below normal"),
    (NORMAL_PRIORITY_CLASS, "Normal"),
    (ABOVE_NORMAL_PRIORITY_CLASS, "Above normal"),
    (HIGH_PRIORITY_CLASS, "High"),
];
const EXEC: u32 = PROCESS_POWER_THROTTLING_EXECUTION_SPEED;
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Power {
    control: u32,
    state: u32,
}
impl Power {
    fn read(h: &Handle) -> Option<Self> {
        let mut raw = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ..Default::default()
        };
        if unsafe {
            GetProcessInformation(
                h.0,
                ProcessPowerThrottling,
                std::ptr::from_mut(&mut raw).cast(),
                std::mem::size_of_val(&raw) as u32,
            )
        } == 0
        {
            return None;
        }
        // Ignore system-selected state for options the process doesn't control.
        Some(Self {
            control: raw.ControlMask,
            state: raw.StateMask & raw.ControlMask,
        })
    }
    fn set(self, h: &Handle) -> bool {
        let raw = PROCESS_POWER_THROTTLING_STATE {
            Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
            ControlMask: self.control,
            StateMask: self.state,
        };
        unsafe {
            SetProcessInformation(
                h.0,
                ProcessPowerThrottling,
                std::ptr::from_ref(&raw).cast(),
                std::mem::size_of_val(&raw) as u32,
            ) != 0
        }
    }
    fn with_eco(self, on: bool) -> Self {
        let flag = if on { EXEC } else { 0 };
        Self {
            control: (self.control & !EXEC) | flag,
            state: (self.state & !EXEC) | flag,
        }
    }
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Settings {
    pub power: Option<Power>,
    pub priority: u32,
    pub mask: usize,
    pub allowed: usize,
}
impl Settings {
    pub fn eco(self) -> bool {
        self.power.is_some_and(|p| p.state & EXEC != 0)
    }
    pub fn efficiency(self) -> bool {
        self.eco() && self.priority == IDLE_PRIORITY_CLASS
    }
    pub fn toggle_efficiency(&mut self, original: Self) {
        let Some(power) = self.power else {
            return;
        };
        if self.power != original.power || self.efficiency() != original.efficiency() {
            self.priority = original.priority;
            self.power = original.power;
            return;
        }
        let enable = !self.efficiency();
        self.priority = if enable {
            IDLE_PRIORITY_CLASS
        } else {
            NORMAL_PRIORITY_CLASS
        };
        self.power = Some(power.with_eco(enable));
    }
    pub fn choose_priority(&mut self, priority: u32, original: Self) {
        if priority != IDLE_PRIORITY_CLASS && self.efficiency() {
            self.power = if original.efficiency() {
                self.power.map(|p| p.with_eco(false))
            } else {
                original.power
            };
        }
        self.priority = priority;
    }
    pub fn label(self) -> &'static str {
        LEVELS
            .iter()
            .find(|p| p.0 == self.priority)
            .map_or("Unknown", |p| p.1)
    }
    pub fn valid(self) -> bool {
        LEVELS.iter().any(|p| p.0 == self.priority)
            && (self.allowed == 0 || self.mask != 0)
            && self.mask & !self.allowed == 0
    }
}

fn inspect(h: &Handle) -> Result<Settings> {
    let priority = unsafe { GetPriorityClass(h.0) };
    if !LEVELS.iter().any(|p| p.0 == priority) {
        return Err("Priority unavailable or unsupported. Real-time processes cannot be edited.");
    }
    let (mut mask, mut allowed) = (0, 0);
    // A single mask cannot represent a Windows 11 process spanning groups.
    if unsafe {
        GetActiveProcessorGroupCount() != 1
            || GetProcessAffinityMask(h.0, &mut mask, &mut allowed) == 0
    } || mask == 0
        || mask & !allowed != 0
    {
        mask = 0;
        allowed = 0;
    }
    Ok(Settings {
        power: Power::read(h),
        priority,
        mask,
        allowed,
    })
}
pub fn read(key: Key) -> Result<Settings> {
    inspect(&target(key, 0)?)
}
pub fn apply(key: Key, old: Settings, new: Settings) -> Result<Settings> {
    // Only the execution speed bit may change. In particular, preserve
    // the process's independent timer-resolution policy.
    let change_power = old.power != new.power;
    if change_power
        && !old.power.zip(new.power).is_some_and(|(before, after)| {
            before.with_eco(false) == after.with_eco(false) && after.state & !after.control == 0
        })
    {
        return Err("Invalid power settings.");
    }
    if !new.valid() || old.allowed != new.allowed || old == new {
        return Err("Invalid scheduling settings.");
    }
    let h = target(key, PROCESS_SET_INFORMATION)?;
    if inspect(&h)? != old {
        return Err("Settings changed outside Pulse. Reload before editing.");
    }
    let change_mask = new.mask != old.mask;
    if change_mask && unsafe { SetProcessAffinityMask(h.0, new.mask) } == 0 {
        return Err("Windows denied the affinity change.");
    }
    if new.priority != old.priority && unsafe { SetPriorityClass(h.0, new.priority) } == 0 {
        if change_mask
            && (!inspect(&h).is_ok_and(|s| s.mask == new.mask)
                || unsafe { SetProcessAffinityMask(h.0, old.mask) } == 0)
        {
            return Err("Priority denied. Affinity may have changed. Reload to verify.");
        }
        return Err("Windows denied the priority change.");
    }
    if change_power && !new.power.is_some_and(|p| p.set(&h)) {
        // Windows doesn't offer an atomic operation across these three
        // controls. Restore only values that still match our own writes.
        if let Ok(actual) = inspect(&h) {
            if old.priority != new.priority && actual.priority == new.priority {
                unsafe {
                    SetPriorityClass(h.0, old.priority);
                }
            }
            if change_mask && actual.mask == new.mask {
                unsafe {
                    SetProcessAffinityMask(h.0, old.mask);
                }
            }
        }
        return if inspect(&h) == Ok(old) {
            Err("Windows denied the power change. Previous settings restored.")
        } else {
            Err("Power change failed. Other settings may have changed. Reload to verify.")
        };
    }
    if inspect(&h) != Ok(new) {
        return Err("Could not verify the change. Reload to check the current settings.");
    }
    Ok(new)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_masks_and_realtime() {
        let mut s = Settings {
            power: None,
            priority: NORMAL_PRIORITY_CLASS,
            mask: 1,
            allowed: 5,
        };
        assert!(s.valid());
        for mask in [0, 2, 7] {
            s.mask = mask;
            assert!(!s.valid());
        }
        s.mask = 1;
        s.priority = REALTIME_PRIORITY_CLASS;
        assert!(!s.valid());
    }
    #[test]
    fn efficiency_preserves_timer_policy_and_staged_affinity() {
        let timer = PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION;
        let old = Settings {
            priority: BELOW_NORMAL_PRIORITY_CLASS,
            mask: 3,
            allowed: 3,
            power: Some(Power {
                control: timer,
                state: timer,
            }),
        };
        let mut s = old;
        s.mask = 1;
        s.toggle_efficiency(old);
        assert!(s.efficiency());
        assert_eq!(
            s.power,
            Some(Power {
                control: timer | EXEC,
                state: timer | EXEC
            })
        );
        s.toggle_efficiency(old);
        assert_eq!(s, Settings { mask: 1, ..old });
        s.toggle_efficiency(old);
        let on = s;
        s.choose_priority(ABOVE_NORMAL_PRIORITY_CLASS, on);
        assert!(!s.eco());
        assert_eq!(s.power, old.power);
        s = on;
        s.toggle_efficiency(on);
        assert_eq!(s.priority, NORMAL_PRIORITY_CLASS);
        assert_eq!(s.power, old.power);
    }
    #[test]
    fn child_roundtrip() {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "actions::tests::sleeper"])
            .spawn()
            .unwrap();
        let pid = child.id();
        let born = times(&open(pid, 0).unwrap()).unwrap().0;
        let key = Key { pid, born };
        let old = read(key).unwrap();
        if old.power.is_some() {
            let mut efficient = old;
            efficient.toggle_efficiency(old);
            assert_eq!(apply(key, old, efficient), Ok(efficient));
            assert_eq!(read(key), Ok(efficient));
            assert_eq!(apply(key, efficient, old), Ok(old));
        }
        let mut new = old;
        new.priority = if old.priority == NORMAL_PRIORITY_CLASS {
            BELOW_NORMAL_PRIORITY_CLASS
        } else {
            NORMAL_PRIORITY_CLASS
        };
        new.mask = old.mask & old.mask.wrapping_neg();
        assert!(apply(
            Key {
                pid,
                born: born + 1
            },
            old,
            new
        )
        .is_err());
        assert_eq!(apply(key, old, new), Ok(new));
        assert!(apply(key, old, new).is_err());
        assert_eq!(read(key), Ok(new));
        assert_eq!(apply(key, new, old), Ok(old));
        child.kill().unwrap();
        child.wait().unwrap();
        assert!(read(key).is_err());
    }
}
