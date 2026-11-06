//! `reachable_classes`: the classes of a name a call may mean.

use super::is_method_owner_kind::is_method_owner_kind;
use crate::resolve::context::ResolutionContext;
use crate::resolve::name_match::prefer_call_site_file;
use crate::resolve::name_match::visibility::is_lexically_reachable;
use crate::resolve::types::UnresolvedRef;
use crate::shared::{is_test_path, Node};

/// The method owners named `name` that a call may mean, the call site's own file's first (#1079), in the fork's
/// class-strategy loop order: the reference's language only, lexically reachable from the call (a class a function
/// declares is named only in there), and never a test suite's class from production code.
pub(crate) fn reachable_classes(
    name: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Vec<Node> {
    let production = !is_test_path(&r.file_path);
    let owners: Vec<Node> = ctx
        .get_nodes_by_name(name)
        .into_iter()
        .filter(is_method_owner_kind)
        .collect();
    prefer_call_site_file(owners, &r.file_path)
        .into_iter()
        .filter(|c| c.language == r.language)
        .filter(|c| is_lexically_reachable(c, r, ctx))
        .filter(|c| !(production && is_test_path(&c.file_path)))
        .collect()
}
