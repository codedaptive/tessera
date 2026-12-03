//! `ToolRegistry::register_cli_command`.

use super::{CliCommand, ToolRegistry};

impl ToolRegistry {
    /// Adds `command` under `name` at the end; a name already registered has its command replaced in place, so a
    /// name always means one command.
    pub fn register_cli_command(&mut self, name: &'static str, command: Box<dyn CliCommand>) {
        match self.cli_commands.iter().position(|(n, _)| *n == name) {
            Some(i) => self.cli_commands[i].1 = command,
            None => self.cli_commands.push((name, command)),
        }
    }
}
