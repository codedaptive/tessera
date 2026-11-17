//! `UNATTENDED_PROGRAM_NAME`: the command name in a line Tessera writes or prints for a program to run later (S-171).

/// The name for a command line that runs unattended: a line Tessera writes or prints for a program to run later (an
/// MCP config's `serve`, a git hook's `sync`) takes its command name from here, not from `PROGRAM_NAME`. It stays
/// `tessera` when `PROGRAM_NAME` becomes `ts`, because moreutils ships its own `ts`: where that comes first on PATH, a
/// hook that ran `ts sync` would run it and the index would stop refreshing with no report (S-171 item 3, R-27).
pub const UNATTENDED_PROGRAM_NAME: &str = "tessera";
