//! `method_name_candidates`: the methods a by-name guess for a member call chooses among.

use super::is_react_lifecycle_method::is_react_lifecycle_method;
use super::is_vue_component_method::is_vue_component_method;
use super::owner_name::owner_name;
use crate::js::is_import_binding;
use crate::name_match::ambiguous_name_ceiling::AMBIGUOUS_NAME_CEILING;
use crate::name_match::dart_scope::is_foreign_unnamed_dart_extension_member;
use crate::name_match::ExactNameMemo;
use crate::js::is_js_family;
use crate::name_match::visibility::is_lexically_reachable;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::UnresolvedRef;
use ::shared::is_test_path;
use ::shared::Language;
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
/// 3's filters, name-matcher.ts:25314-25401): every method of the name, of the reference's language when there is
/// one; for a JS-family receiver the file imports (`is_import_binding`), none in the calling file, since the receiver
/// is another module's value (`narrowed` when one went, :25341-25352); none that is a framework view's dispatched
/// action (`narrowed`); none of another library's unnamed Dart extension (`is_foreign_unnamed_dart_extension_member`,
/// `narrowed`, :25361-25366); none of a test suite's from production code; only those lexically reachable
/// (`scoped_out` when one went); then none of the JS family's framework-called methods (`js_component_methods`,
/// `narrowed`). `None` above the ambiguous-name ceiling (#999), where no receiver-word score picks reliably. The
/// fork's Kotlin extension and number filters come with that language.
pub(crate) fn method_name_candidates(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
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
    let js = is_js_family(r.language);
    let mut narrowed = js
        && is_import_binding(receiver, r, ctx, imports)
        && drops(&mut targets, |m| m.file_path != r.file_path);
    narrowed |= drops(&mut targets, |m| {
        !(DISPATCHED_ACTIONS.contains(&m.name.as_str())
            && is_dispatched_owner(owner_name(m).unwrap_or("")))
    });
    if targets.iter().any(|m| m.language == Language::Dart && m.kind == NodeKind::Method) {
        // This step's callers carry no resolver memo; one for this call caches across its candidates.
        let memo = ExactNameMemo::default();
        narrowed |= drops(&mut targets, |m| !is_foreign_unnamed_dart_extension_member(m, &r.file_path, ctx, &memo));
    }
    if !is_test_path(&r.file_path) {
        targets.retain(|m| !is_test_path(&m.file_path));
    }
    let scoped_out = drops(&mut targets, |m| is_lexically_reachable(m, r, ctx));
    narrowed |= js && js_component_methods(&mut targets, receiver, r, ctx);
    Some((targets, narrowed, scoped_out))
}

/// Keeps the targets `keep` accepts; true when any went.
fn drops(targets: &mut Vec<Node>, keep: impl Fn(&Node) -> bool) -> bool {
    let before = targets.len();
    targets.retain(|m| keep(m));
    targets.len() != before
}

/// Drops the methods a JS framework calls itself, true when any went: a Vue component's own method unless the call is
/// `this.m()` in its file (`is_vue_component_method`, :25385-25392), and, for a receiver other than `this` or `super`,
/// a React class component's lifecycle method (`is_react_lifecycle_method`, :25394-25400).
fn js_component_methods(
    targets: &mut Vec<Node>,
    receiver: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> bool {
    let vue = drops(targets, |m| {
        !is_vue_component_method(m) || (receiver == "this" && m.file_path == r.file_path)
    });
    let react = !matches!(receiver, "this" | "super")
        && drops(targets, |m| !is_react_lifecycle_method(m, ctx));
    vue || react
}
