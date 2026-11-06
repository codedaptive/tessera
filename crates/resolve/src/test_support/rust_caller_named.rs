//! `RustCaller::named`: the declaration with a fixture name.

use super::RustCaller;
use crate::resolve::context::ResolutionContext;
use crate::shared::Node;

impl RustCaller {
    /// The node named `name` declared in `file`.
    pub(crate) fn named(&self, file: &str, name: &str) -> Node {
        let nodes = self.ctx.get_nodes_in_file(file);
        nodes
            .into_iter()
            .find(|n| n.name == name)
            .unwrap_or_else(|| panic!("{file}: no {name}"))
    }
}
