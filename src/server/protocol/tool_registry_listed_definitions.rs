//! `ToolRegistry::listed_definitions`: what `tools/list` shows one session.

use super::ToolRegistry;
use crate::server::allowlist::ToolAllowlist;
use serde_json::Value;

impl ToolRegistry {
    /// `definitions` (registration order, `projectPath` required) of the tools `allowlist` lists: the ones it
    /// names, or the default surface when it names none. A tool left out is absent from the list, not merely
    /// refused when called.
    pub fn listed_definitions(&self, allowlist: &ToolAllowlist) -> Vec<Value> {
        self.tools
            .iter()
            .zip(self.definitions())
            .filter(|(tool, _)| allowlist.is_listed(tool.name()))
            .map(|(_, definition)| definition)
            .collect()
    }
}
