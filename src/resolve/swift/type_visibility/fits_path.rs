//! `SwiftTypes::fits_path`: does a type's qualified name fit the path a site wrote?

use super::is_type_kind::is_type_kind;
use super::swift_types::SwiftTypes;
use crate::shared::Node;

impl SwiftTypes<'_> {
    /// Does a type's qualified name fit the path a site wrote? A type declared in
    /// `extension API.PackageController.GetRoute` is `GetRoute::Model`, so its name may be a tail of the path; a
    /// module-qualified `Foundation.Date` names a top-level type.
    pub(super) fn fits_path(&self, node: &Node, path: &str) -> bool {
        let qn = node.qualified_name.as_str();
        if qn == path || qn.ends_with(&format!("::{path}")) {
            return true;
        }
        let Some(head) = path.strip_suffix(&format!("::{qn}")) else {
            return false;
        };
        if qn.contains("::") {
            return true;
        }
        let parent_name = head.rsplit("::").next().unwrap_or(head);
        // A member declared under `#if` in a type's body can be indexed at the top level (the grammar ends
        // `enum NIOBSDSocket {` at an `#if` right inside it, so `typealias Handle` loses its parent). It still shares a
        // file with a declaration or extension of the parent the site names.
        if self
            .ctx
            .get_nodes_in_file(&node.file_path)
            .iter()
            .any(|p| p.name == parent_name && is_type_kind(p.kind) && p.id != node.id)
        {
            return true;
        }
        // `App.Build`: a top-level type under a qualifier that names no type, a module.
        !head.contains("::") && !self.names_a_type(head)
    }
}
