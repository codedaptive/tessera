//! `cpp_enclosing_lookup`: a C++ name looked up in the scopes around its holder, short of the global scope.

use super::cpp_declared_named::cpp_declared_named;
use super::cpp_parent_scope::cpp_parent_scope;
use super::cpp_scopes_within::cpp_scopes_within;
use super::scope_has_bases::scope_has_bases;
use ::resolve_base::context::ResolutionContext;
use ::shared::{Node, NodeKind};

/// `name` looked up from `holder`'s scope (an alias's enclosing scope) and each scope around it short of the global
/// one, the innermost first (the lexical step of the fork's `lookUpCppClass`, cpp-supertypes.ts:274-278), for code at
/// `line` that `visible` admits. None: no such scope declares it, and lookup goes on. `Some(None)`: no edge, either
/// because the scope that declares it cannot tell which declaration is meant (`cpp_declared_named`), or because a
/// scope missed is a class with bases, whose members the fork looks in next (`memberOf`, cpp-type-aliases.ts:578-614)
/// and this port does not. Else `Some(Some(node))`, the type found.
pub(super) fn cpp_enclosing_lookup(
    name: &str,
    holder: &Node,
    line: u32,
    ctx: &dyn ResolutionContext,
    visible: &impl Fn(&Node) -> bool,
) -> Option<Option<Node>> {
    let scope = match holder.kind {
        NodeKind::TypeAlias => cpp_parent_scope(&holder.qualified_name),
        _ => holder.qualified_name.as_str(),
    };
    for enclosing in cpp_scopes_within(scope).iter().filter(|s| !s.is_empty()) {
        let found = cpp_declared_named(&format!("{enclosing}::{name}"), &holder.file_path, line, ctx, visible);
        if found.is_some() {
            return found;
        }
        if scope_has_bases(enclosing, ctx) {
            return Some(None);
        }
    }
    None
}
