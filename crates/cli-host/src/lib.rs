//! Command-line server and builder startup, supervision and worktree hooks.

pub mod builder_command;
pub mod daemon_command;
mod install_liveness_watchdog;
mod install_ppid_watchdog;
mod parse_serve_args;
mod run_server_process;
pub mod serve_command;
pub mod serve_direct;
mod serve_builder;
mod serve_engine;
mod serve_info_text;
mod serve_options;
mod serve_through_server;
mod serve_tty_text;
pub mod worktree_hook_command;
pub use builder_command::builder_command;
pub use daemon_command::daemon_command;
pub use install_liveness_watchdog::install_liveness_watchdog;
pub use install_ppid_watchdog::install_ppid_watchdog;
pub use parse_serve_args::parse_serve_args;
pub use run_server_process::run_server_process;
pub use serve_command::serve_command;
pub use serve_direct::serve_direct;
pub use serve_options::ServeOptions;
pub use serve_through_server::serve_through_server;
pub use worktree_hook_command::worktree_hook_command;
use serve_builder::serve_builder;
use serve_engine::serve_engine;
#[cfg(test)]
mod builder_command_tests;
#[cfg(test)]
mod daemon_command_tests;
#[cfg(test)]
mod install_liveness_watchdog_tests;
#[cfg(test)]
mod install_ppid_watchdog_tests;
#[cfg(test)]
mod parse_serve_args_tests;
#[cfg(test)]
mod run_server_process_tests;
#[cfg(test)]
mod serve_command_tests;
#[cfg(test)]
mod serve_direct_tests;
#[cfg(test)]
mod serve_builder_tests;
#[cfg(test)]
mod serve_engine_tests;
#[cfg(test)]
mod serve_info_text_tests;
#[cfg(test)]
mod serve_options_tests;
#[cfg(test)]
mod serve_through_server_tests;
#[cfg(test)]
mod serve_tty_text_tests;
#[cfg(test)]
mod worktree_hook_command_tests;
