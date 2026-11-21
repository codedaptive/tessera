//! `defined_by_includer`: the type a header names and only a source file including it defines.

use std::collections::HashSet;

use super::cpp_scopes_within::cpp_scopes_within;
use super::is_cpp_type::is_cpp_type;
use ::resolve_base::context::ResolutionContext;
use ::shared::{Node, NodeKind};

/// The C or C++ class, struct, union or enum `path` (segments joined by `::`) names from `scope` or a scope enclosing
/// it, when exactly one such definition is in a file of `includers_of_file`, the files that include the one asking:
/// `struct Rep; Rep* rep_;`, `struct dictEntry *e`. Several would be a guess. The fork's `definedByIncluder`
/// (cpp-supertypes.ts:189-205), given the path already segmented and the includers already read.
pub(super) fn defined_by_includer(
    path: &str,
    scope: &str,
    ctx: &dyn ResolutionContext,
    includers_of_file: &HashSet<String>,
) -> Option<Node> {
    let spelled: HashSet<String> = cpp_scopes_within(scope)
        .into_iter()
        .map(|within| if within.is_empty() { path.to_owned() } else { format!("{within}::{path}") })
        .collect();
    let last = path.rsplit("::").next().unwrap_or(path);
    let mut defined = ctx.get_nodes_by_name(last).into_iter().filter(|n| {
        is_cpp_type(n)
            && n.kind != NodeKind::TypeAlias
            && spelled.contains(&n.qualified_name)
            && includers_of_file.contains(&n.file_path)
    });
    let only = defined.next()?;
    defined.next().is_none().then_some(only)
}
