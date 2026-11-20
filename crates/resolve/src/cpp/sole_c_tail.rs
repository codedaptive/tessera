//! `sole_c_tail`: the only C type of a name a file can see, when lookup found none.

use super::is_cpp_type::is_cpp_type;
use ::resolve_base::context::ResolutionContext;
use ::shared::{Language, Node};

/// The one visible C type named `name` (its qualified name `name` or ending `::name`) other than `holder`, preferring
/// those in `holder`'s own file; None when there are none or several (fork `lookUpCppClass`'s tail for a declared
/// type, cpp-supertypes.ts:323-333). Only C: a C++ name no lookup found is outside the project far more often than it
/// is a type of some other scope.
pub(super) fn sole_c_tail(
    name: &str,
    holder: &Node,
    ctx: &dyn ResolutionContext,
    visible: impl Fn(&Node) -> bool,
) -> Option<Node> {
    let suffix = format!("::{name}");
    let tail: Vec<Node> = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(|n| {
            is_cpp_type(n)
                && n.language == Language::C
                && n.id != holder.id
                && visible(n)
                && (n.qualified_name == name || n.qualified_name.ends_with(&suffix))
        })
        .collect();
    let own: Vec<&Node> = tail.iter().filter(|n| n.file_path == holder.file_path).collect();
    match own.as_slice() {
        [one] => Some((*one).clone()),
        [] if tail.len() == 1 => tail.into_iter().next(),
        _ => None,
    }
}
