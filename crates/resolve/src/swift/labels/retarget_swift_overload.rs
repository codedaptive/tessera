//! `retarget_swift_overload`: move a Swift call to the overload its argument labels fit.

use super::paren_list_after::paren_list_after;
use super::swift_argument_labels::swift_argument_labels;
use super::swift_labels_fit::swift_labels_fit;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// The owner part of a qualified name (`Owner` for `Owner::name`; empty at the top level).
fn owner(n: &Node) -> &str {
    n.qualified_name.rsplit_once("::").map_or("", |(o, _)| o)
}

/// A Swift call's answer moved to the overload its argument labels fit (the Swift branch of the fork's
/// `retargetSelfOverload`): Swift overloads by argument label as much as by count, so Alamofire's
/// `self.tableView(tableView, numberOfRowsInSection: section)` inside `tableView(_:titleForHeaderInSection:)` is the
/// other `tableView`. Only a method or function with same-owner overloads in its file moves, only when its own
/// parameter list does not fit the call's labels, and only to the one sibling whose list does; a list that cannot be
/// read changes nothing.
pub(crate) fn retarget_swift_overload(
    found: ResolvedRef,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> ResolvedRef {
    if r.language != Language::Swift || r.reference_kind != ReferenceKind::Edge(EdgeKind::Calls) {
        return found;
    }
    let Some(own) = ctx.get_node_by_id(&found.target_node_id) else {
        return found;
    };
    if !matches!(own.kind, NodeKind::Method | NodeKind::Function) {
        return found;
    }
    let siblings: Vec<Node> = ctx
        .shared_nodes_in_file(&own.file_path)
        .iter()
        .filter(|n| n.id != own.id && n.name == own.name && owner(n) == owner(&own))
        .filter(|n| matches!(n.kind, NodeKind::Method | NodeKind::Function))
        .cloned()
        .collect();
    let params = |n: &Node| paren_list_after(&n.file_path, n.start_line, 0, &own.name, ctx);
    if siblings.is_empty() || params(&own).is_none() {
        return found;
    }
    let Some(args) = paren_list_after(&r.file_path, r.line, r.column, &own.name, ctx) else {
        return found;
    };
    let labels = swift_argument_labels(&args);
    let fits = |n: &Node| params(n).map(|list| swift_labels_fit(&labels, &list));
    if fits(&own) != Some(false) {
        return found;
    }
    let fit: Vec<&Node> = siblings.iter().filter(|s| fits(s) == Some(true)).collect();
    match fit.as_slice() {
        [one] => ResolvedRef {
            target_node_id: one.id.clone(),
            ..found
        },
        _ => found,
    }
}
