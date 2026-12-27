//! Opt-in diagnostics. The portable build contains no trace collector.
use std::{
    fs::OpenOptions,
    io::Write,
    sync::{Mutex, OnceLock},
    time::Instant,
};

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
