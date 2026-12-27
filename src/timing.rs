use std::ptr::null;
use windows_sys::Win32::{
    Foundation::{FILETIME, SYSTEMTIME},
    System::{SystemInformation::GetSystemTimeAsFileTime, Time::*},
};

// Process creation timestamps are Windows UTC file times. Read the wall
// clock once for all rows, independently of the monotonic CPU-rate clock.
pub fn now() -> u64 {
    let mut time = FILETIME::default();
    unsafe {
        GetSystemTimeAsFileTime(&mut time);
    }
    crate::collect::filetime(time)
}

pub fn age_seconds(born: u64, now: u64) -> Option<u32> {
    if born == 0 {
        return None;
    }
    u32::try_from(now.checked_sub(born)? / 10_000_000).ok()
}

// Coarsen only the displayed value and repaint key. Filtering still uses whole seconds.
pub fn display_age(age: u32) -> u32 {
    let unit = match age {
        0..3600 => 1,
        3600..86400 => 60,
        _ => 3600,
    };
    age / unit * unit
}

pub fn age_label(age: u32) -> String {
    match age {
        0..60 => format!("{age}s"),
        60..3600 => format!("{}m {:02}s", age / 60, age % 60),
        3600..86400 => format!("{}h {:02}m", age / 3600, age / 60 % 60),
        _ => format!("{}d {:02}h", age / 86400, age / 3600 % 24),
    }
}

pub fn sample_time(at: std::time::Instant) -> String {
    let ticks = at.elapsed().as_nanos() / 100;
    let stamp = started(now().saturating_sub(ticks as u64));
    stamp.rsplit(' ').next().unwrap_or("—").into()
}

pub fn started(t: u64) -> String {
    let mut utc = SYSTEMTIME::default();
    let mut local = utc;
    let ft = FILETIME {
        dwLowDateTime: t as u32,
        dwHighDateTime: (t >> 32) as u32,
    };
    unsafe {
        if t == 0
            || FileTimeToSystemTime(&ft, &mut utc) == 0
            || SystemTimeToTzSpecificLocalTime(null(), &utc, &mut local) == 0
        {
            return "Unknown".into();
        }
    }
    format!(
        "{:04}-{:02}-{:02}  {:02}:{:02}:{:02}",
        local.wYear, local.wMonth, local.wDay, local.wHour, local.wMinute, local.wSecond
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_and_future_times_are_distinct_from_a_new_process() {
        assert_eq!(age_seconds(0, 100), None);
        assert_eq!(age_seconds(101, 100), None);
        assert_eq!(age_seconds(100, 100), Some(0));
        assert_eq!(age_seconds(100, 10_000_099), Some(0));
        assert_eq!(age_seconds(100, 10_000_100), Some(1));
        assert_eq!(age_seconds(1, u64::MAX), None);
    }

    #[test]
    fn repaint_only_when_the_label_changes() {
        for (seconds, label, key) in [
            (59, "59s", 59),
            (60, "1m 00s", 60),
            (3599, "59m 59s", 3599),
            (3600, "1h 00m", 3600),
            (3659, "1h 00m", 3600),
            (86399, "23h 59m", 86340),
            (86400, "1d 00h", 86400),
            (90001, "1d 01h", 90000),
        ] {
            assert_eq!(age_label(seconds), label);
            assert_eq!(display_age(seconds), key);
        }
    }
}
