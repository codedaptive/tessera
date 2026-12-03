//! Command-line navigation queries and their presentation, the `explore`, `context` and `affected` commands, and the
//! `checkpoint` command (a report; `--fresh` syncs through the server's builder). Each command's CLI side asks the
//! machine server; its server side (the `*CliCommand` types) renders the answer from the server's open project.

pub mod checkpoint_command;
pub mod explore_commands;
pub mod nav_commands;
