//! `ToolRegistry::cli_index_gate`.

use super::{CliIndexGate, ToolRegistry};

impl ToolRegistry {
    /// The CLI index gate, when one is set.
    pub fn cli_index_gate(&self) -> Option<&dyn CliIndexGate> {
        self.cli_index_gate.as_deref()
    }
}
