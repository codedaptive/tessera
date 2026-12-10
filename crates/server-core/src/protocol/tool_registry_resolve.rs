//! `ToolRegistry::resolve`.

use super::{Tool, ToolRegistry};

impl ToolRegistry {
    /// The tool a call names: the one registered under exactly `name`, else the one registered under
    /// `codegraph_<name>`.
    ///
    /// 0.2.0 bridge, dropped after 0.2.0 publishes: a tool the tools lane registers itself (`parse_check`, from
    /// tool-parse-check) keeps its old `codegraph_` name until the 0.2.0 batch lands it bare (spec rule 0), while
    /// the CLI asks for the bare name; `tools/call` passes the name the client sends, and the listing shows that tool
    /// as `codegraph_parse_check` until then. The fallback only widens a bare name to the old one,
    /// never the reverse, so a call that names `codegraph_<x>` still finds only a tool registered under that exact
    /// name.
    pub fn resolve(&self, name: &str) -> Option<&dyn Tool> {
        self.get(name).or_else(|| self.get(&format!("codegraph_{name}")))
    }
}
