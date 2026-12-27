#![cfg_attr(not(test), windows_subsystem = "windows")]
#[cfg(not(all(target_os = "windows", target_arch = "x86_64")))]
compile_error!("Pulse currently targets x86_64-pc-windows-msvc");
#[cfg(feature = "startup-trace")]
mod startup;
macro_rules! checkpoint {
    ($stage:literal) => {{
        #[cfg(feature = "startup-trace")]
        crate::startup::record($stage);
    }};
}
mod actions;
mod catalog;
mod collect;
mod desktops;
mod gpu;
mod model;
mod network;
mod owners;
mod sessions;
mod timing;
mod ui;
mod watch;
mod workers;
fn main() {
    checkpoint!("main");
    unsafe { ui::run() }
}
