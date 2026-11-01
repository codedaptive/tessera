//! `module_identity_of`: the SwiftPM module identity of a node's file.

use crate::resolve::swift::module::swift_module_identity;
use crate::shared::Node;

/// The `swift_module_identity` of the file `node` is in.
pub(super) fn module_identity_of(node: &Node) -> Option<String> {
    swift_module_identity(&node.file_path)
}
