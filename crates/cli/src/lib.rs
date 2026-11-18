//! CLI: the command line. `serve` (`serve --mcp [--focus <dir>]... [-p <path>]`), the MCP server an agent
//! launches for itself (the proxy to the machine server, the machine server itself, or a direct session),
//! `botlink`, one MCP operation per process for agents that cannot hold an MCP connection,
//! `worktree-hook`, the worktree PreToolUse hook, and `builder`, the index builder process the server starts.

mod cwd_route;
#[cfg(test)]
mod cwd_route_tests;
mod help_route;
mod help_route_type;
#[cfg(test)]
mod help_route_tests;
mod prompt_hook_in;
#[cfg(test)]
mod prompt_hook_in_tests;
mod run_install;
#[cfg(test)]
mod run_install_tests;
mod run_project;
#[cfg(test)]
mod run_project_tests;
mod run_cwd_command;
#[cfg(test)]
mod run_cwd_command_tests;
pub mod registry;

pub mod run;
mod stdin_route;
#[cfg(test)]
mod stdin_route_tests;
pub use run::run;
pub use run_cwd_command::run_cwd_command;
mod write_program_help;
#[cfg(test)]
mod write_program_help_tests;
