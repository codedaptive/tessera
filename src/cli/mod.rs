//! CLI: the command line. `serve` (`serve --mcp [--focus <dir>]... [-p <path>]`), the MCP server an agent
//! launches for itself (the proxy to the machine server, the machine server itself, or a direct session),
//! `botlink`, one MCP operation per process for agents that cannot hold an MCP connection,
//! `worktree-hook`, the worktree PreToolUse hook, and `builder`, the index builder process the server starts.
//! Owned by the server lane.

mod ansi_colors;
mod ansi_colors_enabled;
mod ascii_glyphs;
mod colors;
mod colors_paint;
mod plain_colors;
pub mod botlink;
mod builder_command;
mod daemon_command;
mod format_duration;
mod glyphs;
mod glyphs_for_terminal;
mod index_support;
mod index_commands;
mod install_liveness_watchdog;
mod install_ppid_watchdog;
mod nav_commands;
mod parse_serve_args;
mod run;
mod run_server_process;
mod serve_command;
mod serve_direct;
mod serve_builder;
mod serve_engine;
mod serve_env;
mod serve_env_from_process;
mod serve_info_text;
mod serve_mode;
mod serve_options;
mod serve_through_server;
mod serve_tty_text;
mod supports_unicode;
mod unicode_glyphs;
mod worktree_hook_command;

pub use ansi_colors::ANSI_COLORS;
pub use ansi_colors_enabled::ansi_colors_enabled;
pub use ascii_glyphs::ASCII_GLYPHS;
pub use colors::Colors;
pub use plain_colors::PLAIN_COLORS;
pub use builder_command::builder_command;
pub use daemon_command::daemon_command;
pub use format_duration::format_duration;
pub use glyphs::Glyphs;
pub use glyphs_for_terminal::glyphs_for_terminal;
pub use install_liveness_watchdog::install_liveness_watchdog;
pub use install_ppid_watchdog::install_ppid_watchdog;
pub use index_commands::index_maintenance_command;
pub use parse_serve_args::parse_serve_args;
pub use run::run;
pub use run_server_process::run_server_process;
pub use serve_command::serve_command;
pub use serve_direct::serve_direct;
pub use serve_env::ServeEnv;
pub use serve_mode::ServeMode;
pub use serve_options::ServeOptions;
pub use serve_through_server::serve_through_server;
pub use supports_unicode::supports_unicode;
pub use unicode_glyphs::UNICODE_GLYPHS;
pub use worktree_hook_command::worktree_hook_command;

use serve_builder::serve_builder;
use serve_engine::serve_engine;

#[cfg(test)]
mod ansi_colors_enabled_tests;
#[cfg(test)]
mod ansi_colors_tests;
#[cfg(test)]
mod ascii_glyphs_tests;
#[cfg(test)]
mod colors_paint_tests;
#[cfg(test)]
mod colors_tests;
#[cfg(test)]
mod plain_colors_tests;
#[cfg(test)]
mod builder_command_tests;
#[cfg(test)]
mod daemon_command_tests;
#[cfg(test)]
mod format_duration_tests;
#[cfg(test)]
mod glyphs_for_terminal_tests;
#[cfg(test)]
mod glyphs_tests;
#[cfg(test)]
mod install_liveness_watchdog_tests;
#[cfg(test)]
mod install_ppid_watchdog_tests;
#[cfg(test)]
mod parse_serve_args_tests;
#[cfg(test)]
mod test_out;

#[cfg(test)]
mod run_server_process_tests;
#[cfg(test)]
mod run_tests;
#[cfg(test)]
mod serve_command_tests;
#[cfg(test)]
mod serve_direct_tests;
#[cfg(test)]
mod serve_builder_tests;
#[cfg(test)]
mod serve_engine_tests;
#[cfg(test)]
mod serve_env_from_process_tests;
#[cfg(test)]
mod serve_env_tests;
#[cfg(test)]
mod serve_info_text_tests;
#[cfg(test)]
mod serve_mode_tests;
#[cfg(test)]
mod serve_options_tests;
#[cfg(test)]
mod serve_through_server_tests;
#[cfg(test)]
mod serve_tty_text_tests;
#[cfg(test)]
mod supports_unicode_tests;
#[cfg(test)]
mod unicode_glyphs_tests;
#[cfg(test)]
mod worktree_hook_command_tests;
