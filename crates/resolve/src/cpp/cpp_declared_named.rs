//! `cpp_declared_named`: what one fully qualified C or C++ type name declares, as code at a site sees it.

use super::declaration_node::declaration_node;
use super::is_cpp_type::is_cpp_type;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

/// The C/C++ type declared as `qualified` for code at `line` of `file` that `visible` admits: None when no visible
/// type is declared so (the lookup goes on to the next scope), `Some(None)` when several are and which one is meant
/// cannot be told (`declaration_node`; the lookup stops with no edge), else `Some(Some(node))` (one scope's step of
/// the fork's `lookUpCppClass` with
/// `cppTypeNamed` and `classNode`, cpp-supertypes.ts:278, :315, :374-378).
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
