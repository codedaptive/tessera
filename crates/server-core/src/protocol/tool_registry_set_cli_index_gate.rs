//! `ToolRegistry::set_cli_index_gate`.

use super::{CliIndexGate, ToolRegistry};

impl ToolRegistry {
    /// Sets the gate every `codegraph/cliToolCall` passes, replacing any gate set before.
    pub fn set_cli_index_gate(&mut self, gate: Box<dyn CliIndexGate>) {
        self.cli_index_gate = Some(gate);
    }
}
