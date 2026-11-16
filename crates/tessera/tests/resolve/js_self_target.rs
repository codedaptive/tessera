//! Resolve's JS-family self-target rule over the whole extractor and resolver (`Graph`): a call written on something
//! other than the caller's own object does not bind to the caller (fork 4fdda779 `isCollapsedNonRecursion`
//! name-matcher.ts:4423-4427; `isJsGlobalSelf` :4352). S-157 item 3, case 5 of
//! workcrews/resolve/ledger/reports/js-self-target-for-orc.md, "RIT cases for Nagatha". A `rit_` (rule 11, S-155):
//! extract's JavaScript extractor makes the nodes and references, and resolve binds them.
//!
//! Cases 1 and 4 (TypeScript receivers that are not the caller) are below. Cases 2 and 3 (`this.<field>` kept) are held
//! (Orc #11321): a real index leaves `this.next.register` unresolved, so the rule is never reached for them
//! (integration/Nagatha/ledger/reports/js-self-target-rit-blocked.md); they come with resolve-ts-this-field-call.

use crate::support::e2e::Graph;
use ::shared::EdgeKind;

/// Whether `Service`'s method `register` in `file` has a `calls` edge to itself.
fn register_calls_itself(g: &Graph, file: &str) -> bool {
    let ids: Vec<_> = g
        .nodes()
        .iter()
        .filter(|n| n.file_path == file && n.name == "register" && n.qualified_name.starts_with("Service"))
        .map(|n| n.id.clone())
        .collect();
    assert_eq!(ids.len(), 1, "one Service register in {file}: {:?}", g.named("register"));
    g.all_edges().iter().any(|e| e.kind == EdgeKind::Calls && e.source == ids[0] && e.target == ids[0])
}

/// Case 5: in JavaScript, `self` written only as a receiver is the global `self`, not the caller; the same file
/// binding `var self = this;` makes `self` the caller's object, so the self edge stays. The second half shows the edge
/// exists, so the first half's refusal is the rule and not a missing reference.
#[test]
fn rit_javascript_self_is_the_caller_only_when_the_file_binds_it_to_this() {
    let global = "class Service {\n    register() {\n        self.register();\n    }\n}\n";
    let g = Graph::index(&[("src/service.js", global)]);
    assert!(!register_calls_itself(&g, "src/service.js"));
    let bound = "var self = this;\nclass Service {\n    register() {\n        self.register();\n    }\n}\n";
    let g = Graph::index(&[("src/service.js", bound)]);
    assert!(register_calls_itself(&g, "src/service.js"));
}

/// The references named `name` that nothing resolved.
fn unresolved_named(g: &Graph, name: &str) -> usize {
    g.failed().iter().filter(|r| r.reference_name == name).count()
}

/// Case 1: in TypeScript, `scheduler.shared.register()` is a call on another object; it gives `Service::register` no
/// self edge. The fork leaves the call unresolved, and so does Tessera.
#[test]
fn rit_typescript_call_on_another_objects_member_is_not_a_self_call() {
    let src = "class Service {\n    register() {\n        scheduler.shared.register();\n    }\n}\n";
    let g = Graph::index(&[("src/service.ts", src)]);
    assert!(!register_calls_itself(&g, "src/service.ts"));
    assert_eq!(g.failed().len(), 1, "the one call stays unresolved: {:?}", g.failed());
}

/// Case 4: in TypeScript, `this.a.b.register()` with `a: Service` is two links from the caller, which never count as
/// the caller's own object, so the self edge is refused. The index records the call under the bare name `register`,
/// which only `Service::register` carries: the reference reaching `failed` is the rule refusing it.
#[test]
fn rit_typescript_two_links_from_this_are_not_a_self_call() {
    let src = "class Service {\n    a: Service;\n    b: Service;\n    register() {\n        this.a.b.register();\n    }\n}\n";
    let g = Graph::index(&[("src/service.ts", src)]);
    assert!(!register_calls_itself(&g, "src/service.ts"));
    assert_eq!(unresolved_named(&g, "register"), 1, "the call is refused, not missing: {:?}", g.failed());
}
