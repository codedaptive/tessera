//! An assignment's target, for what a method given to it is (the fork's pascalAssignmentTarget,
//! tree-sitter.ts:10100-10124).

use super::super::ExtractorContext;
use super::{PascalAssignedTo, PASCAL_ROUTINE_TYPE};
use ::tree_sitter::Node;

impl ExtractorContext<'_> {
    /// The target's name or dotted name, its head written as its declared type when the routine declares it
    /// (`:TGet.OnGet`); the mode itself for a bare local declared with a routine type written out (`ref`) or with no
    /// type a name stands for (`read`); `None` when the target is no name (`Items[0]`, `TFoo(X).OnGet`) or a dotted
    /// name from such a local. `text` is the text header whose declarations a broken tree's name also sees.
    pub(crate) fn pascal_assignment_target(
        &self,
        target: Option<Node>,
        text: Option<usize>,
    ) -> Option<PascalAssignedTo> {
        let target = target?;
        let mut links = match target.kind() {
            "identifier" => vec![self.walk_source().node_text(target).to_string()],
            "exprDot" => self.pascal_identifier_path(target)?,
            _ => return None,
        };
        if let Some(local) = self.pascal_local_type(&links[0].to_lowercase(), text) {
            let opaque = local.as_deref().is_none_or(|declared| declared == PASCAL_ROUTINE_TYPE);
            if opaque && links.len() == 1 {
                return Some(PascalAssignedTo::Mode(if local.is_some() { "ref" } else { "read" }));
            }
            match local {
                Some(declared) if !opaque => links[0] = format!(":{declared}"),
                _ => return None,
            }
        }
        Some(PascalAssignedTo::Target(links.join(".")))
    }
}
