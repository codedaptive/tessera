//! `ts_own_method`: the method a TS/JS class or interface declares itself under a name.

use ::resolve_base::context::ResolutionContext;
use ::shared::{Node, NodeKind};

/// The last segment of the qualifier of `qualified_name` (all before its last `::`), split on `::` or `.`:
/// `Service` of `Service::register`, `Nested` of `Service::Nested::register`, empty with no `::`.
fn owner_segment(qualified_name: &str) -> &str {
    let qualifier = qualified_name.rfind("::").map_or("", |cut| &qualified_name[..cut]);
    qualifier.rsplit("::").next().and_then(|s| s.rsplit('.').next()).unwrap_or("")
}

/// The first method named `name` among the nodes of `cls`'s file that lie within `cls`'s lines and whose owner
/// segment is `cls`'s name (fork `tsMethodUpChain`'s own-member step, `name-matcher.ts:30600-30604`). None when
/// there is none, also when only a property or field of that name is declared; the fork's walk up the supertypes
/// (:30610-30625) is not ported.
pub(crate) fn ts_own_method(cls: &Node, name: &str, ctx: &dyn ResolutionContext) -> Option<Node> {
    ctx.get_nodes_in_file(&cls.file_path).into_iter().find(|n| {
        n.kind == NodeKind::Method
            && n.name == name
            && n.start_line >= cls.start_line
            && n.end_line <= cls.end_line
            && owner_segment(&n.qualified_name) == cls.name
    })
}
