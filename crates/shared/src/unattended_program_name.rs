//! `UNATTENDED_PROGRAM_NAME`: the command name in a line Tessera writes or prints for a program to run later (S-171).

/// The name a command line uses when it runs unattended: the git hook block's `command -v` and `sync` lines, and the
/// MCP config `serve` prints. It is `tessera`, not `PROGRAM_NAME`'s short name, because moreutils ships its own `ts`:
/// where that comes first on PATH, a hook that ran `ts sync` would run it and the index would stop refreshing with no
/// report (S-171 item 3, R-27). Text a person reads names `PROGRAM_NAME`.
pub const UNATTENDED_PROGRAM_NAME: &str = "tessera";
