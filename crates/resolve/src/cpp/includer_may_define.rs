//! `includer_may_define`: whether a type C++ lookup missed could be one a file including the holder's defines.

use super::cpp_scopes_within::cpp_scopes_within;
use super::is_cpp_type::is_cpp_type;
use ::resolve_base::context::ResolutionContext;
use ::shared::NodeKind;

/// Whether a C or C++ type other than an alias is declared as `name` spelled in `scope` or a scope around it
/// (`scope::name` out to the global `name`): the candidates of the fork's `definedByIncluder` (cpp-supertypes.ts:194-206).
/// Asked once lookup has found no visible type of any of those spellings, so such a type is one only a source file
/// including the holder's could define. Which file includes which is not read here, so that case is undecided rather
/// than no edge.
pub(super) fn includer_may_define(name: &str, scope: &str, ctx: &dyn ResolutionContext) -> bool {
    let spelled: Vec<String> = cpp_scopes_within(scope)
        .into_iter()
        .map(|s| if s.is_empty() { name.to_owned() } else { format!("{s}::{name}") })
        .collect();
    ctx.get_nodes_by_name(name)
        .iter()
        .any(|n| is_cpp_type(n) && n.kind != NodeKind::TypeAlias && spelled.contains(&n.qualified_name))
}
