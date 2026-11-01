//! `RustCaller::node`: the declaration at a fixture position.

use super::{node_at, RustCaller};
use crate::shared::Node;

impl RustCaller {
    /// The node declared on `line` of `file`.
    pub(crate) fn node(&self, file: &str, line: u32) -> Node {
        node_at(&self.ctx, file, line)
    }
}
