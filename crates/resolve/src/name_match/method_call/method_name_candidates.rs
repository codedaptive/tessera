//! `method_name_candidates`: the methods a by-name guess for a member call chooses among.

use super::owner_name::owner_name;
use ::resolve_base::context::ResolutionContext;
use crate::name_match::ambiguous_name_ceiling::AMBIGUOUS_NAME_CEILING;
use crate::name_match::visibility::is_lexically_reachable;
use ::resolve_base::types::UnresolvedRef;
use ::shared::is_test_path;
use ::shared::Node;
use ::shared::NodeKind;

/// HTTP and CRUD action names a framework dispatches to a view or controller (fork `DISPATCHED_ACTIONS`).
const DISPATCHED_ACTIONS: [&str; 17] = [
    "get",
    "post",
    "put",
    "patch",
    "delete",
    "head",
    "options",
    "index",
    "show",
    "store",
    "update",
    "destroy",
    "create",
    "edit",
    "list",
    "retrieve",
    "partial_update",
];

/// Owners whose actions a framework calls (fork `DISPATCHED_OWNER`, `/(?:View|ViewSet|APIView|Controller|Endpoint|ViewMixin)$/`).
fn is_dispatched_owner(owner: &str) -> bool {
    [
        "View",
        "ViewSet",
        "APIView",
        "Controller",
        "Endpoint",
        "ViewMixin",
    ]
    .iter()
    .any(|s| owner.ends_with(s))
}

/// The methods named `method` a by-name guess may take, and how they were narrowed (fork `matchMethodCall` strategy
/// 3's filters): every method of the name, of the reference's language when there is one; none that is a framework
/// view's dispatched action (`narrowed` when one went); none of a test suite's from production code; only those
/// lexically reachable (`scoped_out` when one went). `None` above the ambiguous-name ceiling (#999), where no
/// receiver-word score picks reliably. The fork's JS import, Kotlin extension and number, Dart extension, Vue and
/// React filters come with those languages.
pub(crate) fn method_name_candidates(
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<(Vec<Node>, bool, bool)> {
    let named = ctx.get_nodes_by_name(method);
    if named.len() > AMBIGUOUS_NAME_CEILING {
        return None;
    }
    let methods: Vec<Node> = named
        .into_iter()
        .filter(|n| n.kind == NodeKind::Method && n.name == method)
        .collect();
    let same_language: Vec<Node> = methods
        .iter()
        .filter(|m| m.language == r.language)
        .cloned()
        .collect();
    let mut targets = if same_language.is_empty() {
        methods
    } else {
        same_language
    };
    let before = targets.len();
    targets.retain(|m| {
        !(DISPATCHED_ACTIONS.contains(&m.name.as_str())
            && is_dispatched_owner(owner_name(m).unwrap_or("")))
    });
    let narrowed = targets.len() != before;
    if !is_test_path(&r.file_path) {
        targets.retain(|m| !is_test_path(&m.file_path));
    }
    let before = targets.len();
    targets.retain(|m| is_lexically_reachable(m, r, ctx));
    let scoped_out = targets.len() != before;
    Some((targets, narrowed, scoped_out))
}
