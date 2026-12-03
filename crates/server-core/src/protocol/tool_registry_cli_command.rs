//! `ToolRegistry::cli_command`.

use super::{CliCommand, ToolRegistry};

impl ToolRegistry {
    /// The CLI command registered under exactly `name`, if any.
    pub fn cli_command(&self, name: &str) -> Option<&dyn CliCommand> {
        self.cli_commands.iter().find(|(n, _)| *n == name).map(|(_, c)| c.as_ref())
    }
}
