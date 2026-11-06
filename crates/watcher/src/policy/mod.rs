//! watcher's modules from the sync lane.

mod detect_wsl;
mod is_windows_drive_mount;
mod parse_debounce_env;
mod watch_disabled_reason;
mod watch_probe;
pub use detect_wsl::detect_wsl;
pub use is_windows_drive_mount::is_windows_drive_mount;
pub use parse_debounce_env::parse_debounce_env;
pub use watch_disabled_reason::watch_disabled_reason;
pub use watch_probe::WatchProbe;
#[cfg(test)]
mod detect_wsl_tests;
#[cfg(test)]
mod is_windows_drive_mount_tests;
#[cfg(test)]
mod parse_debounce_env_tests;
#[cfg(test)]
mod watch_disabled_reason_tests;
