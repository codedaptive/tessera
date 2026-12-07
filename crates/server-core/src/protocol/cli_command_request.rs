//! The params of the `codegraph/cliCommand` control request.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

/// One CLI-only command for the server to answer (server spec rule 39, third bullet): the command's name and
/// words after it, the directory it was launched in, the path the server's index walk starts at, and what the
/// command needs of its terminal and process to render as it would in the CLI. The CLI picks no index: the
/// server picks it from `start`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CliCommandRequest {
    /// The command's name as typed (`callers`, `checkpoint`), the key a `CliCommand` is registered under.
    pub command: String,
    /// The words after the command name.
    pub args: Vec<String>,
    /// The absolute directory the command was launched in.
    pub launch_dir: PathBuf,
    /// The absolute path the command's index walk starts at: its path operand resolved against `launch_dir`,
    /// else `launch_dir`.
    pub start: PathBuf,
    /// True when `start` names the index root itself, with no upward walk (grep's `-p`).
    #[serde(default)]
    pub start_is_root: bool,
    /// The glyph set the CLI process picked for its terminal, in the form the CLI side serializes it.
    #[serde(default)]
    pub glyphs: serde_json::Value,
    /// The environment variables the command reads, by name.
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// The command's standard input, for a command that reads it.
    #[serde(default)]
    pub stdin: Option<String>,
}
