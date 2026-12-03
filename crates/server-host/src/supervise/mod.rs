//! Backstops that end a process nobody is served by, as the fork's: the startup-handshake alarm (a session that
//! never receives a byte is an abandoned launch) and the liveness watchdog (a process whose shared state stops
//! answering is wedged, and is killed so a fresh one can start).

pub mod arm_startup_alarm;
mod heard_input;
mod heard_input_buf_read;
mod heard_input_read;
pub mod kill_wedged_process;
pub mod liveness_timeout;
pub mod spawn_liveness_watchdog;
pub mod startup_handshake_timeout;
#[cfg(not(unix))]
pub mod taskkill_process;
pub use arm_startup_alarm::arm_startup_alarm;
pub use heard_input::HeardInput;
pub use kill_wedged_process::kill_wedged_process;
pub use liveness_timeout::liveness_timeout;
pub use spawn_liveness_watchdog::spawn_liveness_watchdog;
pub use startup_handshake_timeout::startup_handshake_timeout;
#[cfg(not(unix))]
pub use taskkill_process::taskkill_process;
#[cfg(test)]
mod arm_startup_alarm_tests;
#[cfg(test)]
mod heard_input_buf_read_tests;
#[cfg(test)]
mod heard_input_read_tests;
#[cfg(test)]
mod heard_input_tests;
#[cfg(test)]
mod kill_wedged_process_tests;
#[cfg(test)]
mod liveness_timeout_tests;
#[cfg(test)]
mod spawn_liveness_watchdog_tests;
#[cfg(test)]
mod startup_handshake_timeout_tests;
#[cfg(all(test, not(unix)))]
mod taskkill_process_tests;
