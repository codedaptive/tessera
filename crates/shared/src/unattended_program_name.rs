//! `UNATTENDED_PROGRAM_NAME`: the command name in a line Tessera writes or prints for a program to run later.

/// The command name for a line that runs unattended: a line Tessera writes or prints for a program to run later (an
/// MCP config's `serve`, a git hook's `sync`) takes its command name from here. It is `ccting`, the binary's one
/// installed name (docs/MISSION), so such a line names the binary that is on PATH; a line naming any other name (such
/// as `tessera sync`) would find no binary.
pub const UNATTENDED_PROGRAM_NAME: &str = "ccting";
