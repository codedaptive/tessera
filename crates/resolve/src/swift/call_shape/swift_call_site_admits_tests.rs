use super::swift_call::SwiftCall;
use super::swift_call_kind::SwiftCallKind;
use super::swift_call_site::SwiftCallSite;
use crate::resolve::context::MemoryContext;
use crate::resolve::test_support::{node, uref};
use crate::shared::{EdgeKind, Language, Node, NodeKind};

fn method(qualified: &str) -> Node {
    node(
        qualified,
        NodeKind::Method,
        "reset",
        qualified,
        "Sources/B.swift",
        Language::Swift,
        1,
    )
}

#[test]
fn a_super_call_admits_only_a_supertypes_member() {
    let ctx = MemoryContext::default();
    let r = uref(
        "f",
        "reset",
        EdgeKind::Calls.into(),
        "Sources/A.swift",
        Language::Swift,
        1,
    );
    let site = SwiftCallSite {
        r: &r,
        call: Some(SwiftCall {
            kind: SwiftCallKind::OnSuper,
            receiver: String::new(),
            label: String::new(),
            subscript: false,
            constructed: None,
        }),
        hierarchy: vec![("Leaf".to_string(), 0), ("Base".to_string(), 1)],
    };
    assert!(site.admits(&method("Base::reset"), &ctx));
    assert!(!site.admits(&method("Leaf::reset"), &ctx));
    assert!(!site.admits(&method("Other::reset"), &ctx));
}

#[test]
fn no_site_admits_everything() {
    let ctx = MemoryContext::default();
    let r = uref(
        "f",
        "reset",
        EdgeKind::Calls.into(),
        "Sources/A.swift",
        Language::Swift,
        1,
    );
    let site = SwiftCallSite {
        r: &r,
        call: None,
        hierarchy: Vec::new(),
    };
    assert!(site.admits(&method("Other::reset"), &ctx));
}
