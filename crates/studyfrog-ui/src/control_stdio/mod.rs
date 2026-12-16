//! `studyfrog --control-stdio [--vault PATH] [--control-read-only] [--control-allow-destructive]
//! [--no-control-socket]`: a headless instance driven by control requests, one per line on standard
//! input, answered on standard output; it also serves the control listener for `studyfrog ctl` (`run/control.sock`, or a loopback port on Windows).
//! Diagnostics go to standard error only.

mod args;
mod clock;
mod engine;
mod headless;
#[cfg(unix)]
mod runner;
mod socket;

pub use args::{ControlArgs, parse_control_args};
pub use clock::system_clock;
pub use engine::engine_new;
pub use headless::run;
#[cfg(unix)]
pub use runner::start_scripts;
