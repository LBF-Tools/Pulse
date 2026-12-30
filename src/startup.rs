//! Opt-in diagnostics. The portable build contains no trace collector.
use std::{
    fs::OpenOptions,
    io::Write,
    sync::{Mutex, OnceLock},
};
use windows_sys::Win32::System::Performance::{QueryPerformanceCounter, QueryPerformanceFrequency};

// Diagnostic builds only. The harness must be able to prove that UI
// commands finished while the collector was actually asleep.
use std::sync::atomic::{AtomicU8, Ordering};
pub const STALL_STATUS: u32 = windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 600;
pub const SEARCH_CAPTURED: u32 = STALL_STATUS + 1;
static STALL: AtomicU8 = AtomicU8::new(0);

pub fn stall_status() -> isize {
    STALL.load(Ordering::Acquire) as isize
}

pub fn delay_scan(first: bool) {
    static MODE: OnceLock<Option<std::ffi::OsString>> = OnceLock::new();
    let mode = MODE.get_or_init(|| std::env::var_os("PULSE_TEST_STALL"));
    if mode
        .as_ref()
        .is_some_and(|v| v == if first { "1" } else { "2" })
        && STALL
            .compare_exchange(0, 1, Ordering::AcqRel, Ordering::Relaxed)
            .is_ok()
    {
        std::thread::sleep(std::time::Duration::from_secs(2));
        STALL.store(2, Ordering::Release);
    }
}

static START: OnceLock<(i64, i64)> = OnceLock::new();
static EVENTS: Mutex<Vec<(&str, u128)>> = Mutex::new(Vec::new());
static FINISHED: OnceLock<()> = OnceLock::new();
static TRACE_SEARCH: OnceLock<bool> = OnceLock::new();

// For the end-to-end probe the controller asks for the trace only after
// the filtered desktop pixels match. Never time the trace file write.
pub fn search_captured() -> isize {
    if TRACE_SEARCH.get() != Some(&true) || FINISHED.set(()).is_err() {
        return 0;
    }
    let events = EVENTS.lock().unwrap();
    isize::from(write_log(&events))
}

pub fn record(stage: &'static str) {
    if FINISHED.get().is_some() {
        return;
    }
    // Use the very same counter sample for the launcher's offset and
    // Pulse's time origin, even if the thread is preempted at entry.
    let mut ticks = 0;
    unsafe { QueryPerformanceCounter(&mut ticks) };
    let &(start, frequency) = START.get_or_init(|| {
        let mut frequency = 0;
        unsafe { QueryPerformanceFrequency(&mut frequency) };
        EVENTS.lock().unwrap().push(("qpc", ticks as u128));
        let _ = TRACE_SEARCH.set(std::env::var_os("PULSE_TRACE_SEARCH").is_some());
        (ticks, frequency)
    });
    let us = (ticks - start) as u128 * 1_000_000 / frequency as u128;
    let mut events = EVENTS.lock().unwrap();
    if FINISHED.get().is_some() {
        return;
    }
    // A disconnected controller must neither grow memory indefinitely
    // nor return a truncated search trace as a successful capture.
    if TRACE_SEARCH.get() == Some(&true) && events.len() >= 256 {
        let _ = FINISHED.set(());
        return;
    }
    events.push((stage, us));
    if stage != "paint" || TRACE_SEARCH.get() == Some(&true) {
        return;
    }
    let _ = FINISHED.set(());
    write_log(&events);
}

fn write_log(events: &[(&str, u128)]) -> bool {
    if let Some(path) = std::env::var_os("PULSE_STARTUP_LOG") {
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
            let line = events
                .iter()
                .map(|(name, t)| format!("{name}={t}"))
                .collect::<Vec<_>>()
                .join(" ");
            return writeln!(file, "{line}").is_ok();
        }
    }
    false
}
