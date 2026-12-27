//! Opt-in diagnostics. The portable build contains no trace collector.
use std::{
    fs::OpenOptions,
    io::Write,
    sync::{Mutex, OnceLock},
    time::Instant,
};

// Diagnostic builds only. Stall the collector once, leaving the UI free
// to accept edits, dismiss the window, or change pages during startup.
pub fn delay_first_scan() {
    static ONCE: std::sync::Once = std::sync::Once::new();
    ONCE.call_once(|| {
        if std::env::var_os("PULSE_TEST_STALL").is_some_and(|v| v == "1") {
            std::thread::sleep(std::time::Duration::from_secs(2));
        }
    });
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
