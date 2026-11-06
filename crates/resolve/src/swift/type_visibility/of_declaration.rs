//! `SwiftTypes::of_declaration`: the members of a type that belong to one copy of it.

use super::declared_in::declared_in;
use super::swift_types::SwiftTypes;
use crate::resolve::name_match::shared_dir_depth;
use crate::shared::{Node, NodeKind};

impl SwiftTypes<'_> {
    /// The members of the type at `path` (its body's and its extensions') that belong to `decl`'s copy of it (fork
    /// `ofDeclaration`). The other copies are the project's other declarations of the name (`types`, extensions
    /// excluded) in other files at that same path; an alias is not one. With none, all the members. Else those in
    /// `decl`'s body, and of the rest (an extension's) those outside every other copy's body and no nearer another copy
    /// by directory than `decl`.
    pub(super) fn of_declaration(
        &self,
        members: Vec<Node>,
        decl: &Node,
        types: &[Node],
        path: &str,
    ) -> Vec<Node> {
        let copies: Vec<&Node> = types
            .iter()
            .filter(|t| {
                t.file_path != decl.file_path
                    && t.kind != NodeKind::TypeAlias
                    && self.type_path(t) == path
            })
            .collect();
        if copies.is_empty() {
            return members;
        }
        members
            .into_iter()
            .filter(|n| {
                if declared_in(n, decl) {
                    return true;
                }
                if copies.iter().any(|c| declared_in(n, c)) {
                    return false;
                }
                let mine = shared_dir_depth(&n.file_path, &decl.file_path);
                copies
                    .iter()
                    .all(|c| shared_dir_depth(&n.file_path, &c.file_path) <= mine)
            })
            .collect()
    }
}
