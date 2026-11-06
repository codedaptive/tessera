//! server-core's modules from the server lane.

mod focus_arg_error;
mod focus_arg_error_display;
mod max_focus_entries;
pub mod normalise_focus_args;
mod normalise_focus_entry;
pub mod session_focus_entries;
pub use focus_arg_error::FocusArgError;
pub use max_focus_entries::MAX_FOCUS_ENTRIES;
pub use normalise_focus_args::normalise_focus_args;
pub use normalise_focus_entry::normalise_focus_entry;
pub use session_focus_entries::session_focus_entries;
#[cfg(test)]
mod focus_arg_error_display_tests;
#[cfg(test)]
mod focus_arg_error_tests;
#[cfg(test)]
mod max_focus_entries_tests;
#[cfg(test)]
mod normalise_focus_args_tests;
#[cfg(test)]
mod normalise_focus_entry_tests;
#[cfg(test)]
mod session_focus_entries_tests;
