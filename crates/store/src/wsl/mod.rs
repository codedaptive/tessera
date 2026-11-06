//! store's modules from the store lane.

mod detect_wsl;
mod is_sqlite_io_error;
mod is_windows_drive_mount;
mod is_wsl_windows_drive;
mod to_wsl_shared_index_error;
mod wsl_shared_index_error;
pub(crate) use is_wsl_windows_drive::is_wsl_windows_drive;
pub(crate) use to_wsl_shared_index_error::to_wsl_shared_index_error;
pub use wsl_shared_index_error::WslSharedIndexError;
#[cfg(test)]
mod detect_wsl_tests;
#[cfg(test)]
mod is_sqlite_io_error_tests;
#[cfg(test)]
mod is_windows_drive_mount_tests;
#[cfg(test)]
mod is_wsl_windows_drive_tests;
#[cfg(test)]
mod to_wsl_shared_index_error_tests;
#[cfg(test)]
mod wsl_shared_index_error_tests;
