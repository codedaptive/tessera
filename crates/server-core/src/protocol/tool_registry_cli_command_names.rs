//! `ToolRegistry::cli_command_names`.

use super::ToolRegistry;

impl ToolRegistry {
    /// The names registered with `register_cli_command`, in registration order; a replaced name keeps its first
    /// place and is listed once.
    pub fn cli_command_names(&self) -> Vec<&'static str> {
        self.cli_commands.iter().map(|(name, _)| *name).collect()
    }
}
