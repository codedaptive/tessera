//! The tools and CLI commands a server answers.

use super::{CliCommand, CliIndexGate, Tool};

/// The tools a session lists and calls, in registration order, one per name; the CLI-only commands the CLI's
/// control connection asks for (`codegraph/cliCommand`), in registration order, one per name, never listed; and
/// the CLI index gate for `codegraph/cliToolCall`, when one is set. The composition root fills it; the server only
/// reads it (`get`, `definitions`, `listed_definitions`, `cli_command`, `cli_index_gate`).
pub struct ToolRegistry {
    pub(super) tools: Vec<Box<dyn Tool>>,
    pub(super) cli_commands: Vec<(&'static str, Box<dyn CliCommand>)>,
    pub(super) cli_index_gate: Option<Box<dyn CliIndexGate>>,
}
