//! `cpp_declared_named`: what one fully qualified C or C++ type name declares, as code at a site sees it.

use super::declaration_node::declaration_node;
use super::is_cpp_type::is_cpp_type;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

/// The C/C++ type declared as `qualified` for code at `line` of `file` that `visible` admits: None when no visible
/// type is declared so (the lookup goes on), `Some(None)` when several are and which one is meant cannot be told
/// (`declaration_node`; no edge), else `Some(Some(node))`: the fork's `classNode` for a declared type
/// (cpp-supertypes.ts:374-378), on the qualified name `cpp_type_named` found.
pub(super) fn cpp_declared_named(
    qualified: &str,
    file: &str,
    line: u32,
    ctx: &dyn ResolutionContext,
    visible: impl Fn(&Node) -> bool,
) -> Option<Option<Node>> {
    let all: Vec<Node> = ctx
        .get_nodes_by_qualified_name(qualified)
        .into_iter()
        .filter(is_cpp_type)
        .collect();
    if !all.iter().any(&visible) {
        return None;
    }
    Some(declaration_node(&all, file, line, visible))
}
