//! The error name of a CLI request whose index is not initialized.

/// The `data.errorName` of a `codegraph/cliCommand` or `codegraph/cliToolCall` error reply when the request's
/// index root holds no initialized index, or the CLI index gate finds its start uncovered; the CLI then prints
/// the command's own not-initialized text.
pub const NOT_INITIALIZED: &str = "notInitialized";
