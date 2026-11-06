//! `rust_trait_of`: a trait's own declaration is not an impl on a namesake type.

use crate::resolve::rust::RustCx;
use crate::shared::{Node, NodeKind};

pub(crate) fn rust_trait_of(method: &Node, cx: RustCx) -> Option<Node> {
    let owner = method
        .qualified_name
        .rsplit_once("::")?
        .0
        .rsplit("::")
        .next()?;
    cx.ctx
        .get_nodes_in_file(&method.file_path)
        .into_iter()
        .find(|t| {
            t.kind == NodeKind::Trait
                && t.name == owner
                && t.start_line <= method.start_line
                && t.end_line >= method.start_line
        })
}
