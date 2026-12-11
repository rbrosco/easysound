pub mod deck;
pub mod dsp;
pub mod engine;
pub mod ai;

#[cfg(target_os = "linux")]
pub mod pulse_ctl;
#[cfg(not(target_os = "linux"))]
#[path = "wasapi_ctl.rs"]
pub mod pulse_ctl;

#[cfg(target_os = "linux")]
#[path = "io_linux.rs"]
pub mod io_backend;
#[cfg(not(target_os = "linux"))]
#[path = "io_cpal.rs"]
pub mod io_backend;
