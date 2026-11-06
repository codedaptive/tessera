//! `unresolved_type_member_edges`: the resolver's own Swift memo answers for its final failures.

use super::ReferenceResolver;
use crate::resolve::test_support::{node_at, swift_project, uref};
use crate::shared::{EdgeKind, Language};

#[test]
fn a_failed_static_call_on_a_project_type_links_to_the_type() {
    let ctx = swift_project(&[("A.swift", "struct MyTool: ParsableCommand {\n}\n")]);
    let resolver = ReferenceResolver::new(&ctx);
    let failed = [
        uref(
            "f",
            "MyTool.main",
            EdgeKind::Calls.into(),
            "B.swift",
            Language::Swift,
            1,
        ),
        uref(
            "f",
            "helper",
            EdgeKind::Calls.into(),
            "B.swift",
            Language::Swift,
            2,
        ),
    ];
    let edges = resolver.unresolved_type_member_edges(&failed);
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].target, node_at(&ctx, "A.swift", 1).id);
    assert_eq!(edges[0].source, "f");
}
