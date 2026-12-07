//! `decl`: a declared node looked up by qualified name.

use ::resolve_base::context::{MemoryContext, ResolutionContext};
use ::shared::Node;

/// The node of `ctx` qualified `qn`, which a test declared.
pub(in crate::name_match::php) fn decl(ctx: &MemoryContext, qn: &str) -> Node {
    ctx.get_nodes_by_qualified_name(qn).remove(0)
}
