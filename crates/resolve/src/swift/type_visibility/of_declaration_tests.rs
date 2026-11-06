use super::swift_memo::SwiftMemo;
use super::swift_types::SwiftTypes;
use crate::resolve::test_support::{node_at, swift_project};

const XA: &str = "x/A.swift";
const YB: &str = "y/B.swift";
const XE: &str = "x/Ext.swift";

#[test]
fn a_copys_own_body_and_the_extensions_nearest_it() {
    let ctx = swift_project(&[
        (XA, "struct T {\n    func a() {}\n}\n"),
        (YB, "struct T {\n    func b() {}\n}\n"),
        (XE, "extension T {\n    func c() {}\n}\n"),
    ]);
    let memo = SwiftMemo::default();
    let t = SwiftTypes::new(&ctx, &memo);
    let (x, y) = (node_at(&ctx, XA, 1), node_at(&ctx, YB, 1));
    let members = vec![
        node_at(&ctx, XA, 2),
        node_at(&ctx, YB, 2),
        node_at(&ctx, XE, 2),
    ];
    let ids = |v: Vec<crate::shared::Node>| v.into_iter().map(|n| n.name).collect::<Vec<_>>();
    let types = [x.clone(), y.clone()];
    assert_eq!(
        ids(t.of_declaration(members.clone(), &x, &types, "T")),
        ["a", "c"]
    );
    assert_eq!(
        ids(t.of_declaration(members.clone(), &y, &types, "T")),
        ["b"]
    );
    assert_eq!(
        ids(t.of_declaration(members, &x, &[x.clone()], "T")).len(),
        3
    );
}
