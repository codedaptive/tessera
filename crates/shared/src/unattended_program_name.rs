//! `UNATTENDED_PROGRAM_NAME`: the command name in a line Tessera writes or prints for a program to run later.

/// The command name for a line that runs unattended: a line Tessera writes or prints for a program to run later (an
/// MCP config's `serve`, a git hook's `sync`) takes its command name from here. It is `ccting`, the one command
/// name the spec sets (docs/MISSION, Names), the same name every other line that names the command uses.
pub const UNATTENDED_PROGRAM_NAME: &str = "ccting";
