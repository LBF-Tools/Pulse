//! Opt-in diagnostics. The portable build contains no trace collector.
use std::{
    fs::OpenOptions,
    io::Write,
    sync::{Mutex, OnceLock},
    time::Instant,
};

// Diagnostic builds only. The harness must be able to prove that UI
// commands finished while the collector was actually asleep.
use std::sync::atomic::{AtomicU8, Ordering};
pub const STALL_STATUS: u32 = windows_sys::Win32::UI::WindowsAndMessaging::WM_APP + 600;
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

pub fn record(stage: &'static str) {
    static START: OnceLock<Instant> = OnceLock::new();
    static EVENTS: Mutex<Vec<(&str, u128)>> = Mutex::new(Vec::new());
    static FINISHED: OnceLock<()> = OnceLock::new();
    if FINISHED.get().is_some() {
        return;
    }
    let us = START.get_or_init(Instant::now).elapsed().as_micros();
    if stage == "main" {
        // Match the launcher’s Stopwatch timestamp before any worker starts.
        let mut ticks = 0;
        unsafe {
            windows_sys::Win32::System::Performance::QueryPerformanceCounter(&mut ticks);
        }
        EVENTS.lock().unwrap().push(("qpc", ticks as u128));
    }
    let mut events = EVENTS.lock().unwrap();
    events.push((stage, us));
    if stage != "paint" {
        return;
    }
    let _ = FINISHED.set(());
    if let Some(path) = std::env::var_os("PULSE_STARTUP_LOG") {
        if let Ok(mut file) = OpenOptions::new().create(true).append(true).open(path) {
            let line = events
                .iter()
                .map(|(name, t)| format!("{name}={t}"))
                .collect::<Vec<_>>()
                .join(" ");
            let _ = writeln!(file, "{line}");
        }
    }
}
