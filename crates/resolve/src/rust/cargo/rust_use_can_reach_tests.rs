use std::collections::BTreeSet;

use super::rust_crate_graph_of_tests::workspace;
use super::rust_use_can_reach::rust_use_can_reach;
use crate::resolve::rust::{RustCx, RustMemo};
use crate::resolve::test_support::{node, uref};
use crate::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

fn roots(r: &[&str]) -> BTreeSet<String> {
    r.iter().map(|s| s.to_string()).collect()
}

#[test]
fn a_use_reaches_the_crates_its_root_depends_on() {
    let ctx = workspace();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let call = uref("f", "spawn", ReferenceKind::Edge(EdgeKind::Calls), "app/tests/notify.rs", Language::Rust, 6);
    let helper = node("h", NodeKind::Function, "spawn", "spawn", "helper/src/task.rs", Language::Rust, 1);
    let example = node("e", NodeKind::Function, "spawn", "spawn", "examples/custom.rs", Language::Rust, 2);
    let thing = node("t", NodeKind::Struct, "Thing", "Thing", "types/src/lib.rs", Language::Rust, 1);
    assert!(rust_use_can_reach(&roots(&["helper"]), &helper, &call, cx));
    assert!(!rust_use_can_reach(&roots(&["helper"]), &example, &call, cx));
    assert!(rust_use_can_reach(&roots(&["facade"]), &thing, &call, cx));
    assert!(!rust_use_can_reach(&roots(&["crate"]), &helper, &call, cx));
    assert!(rust_use_can_reach(&roots(&["some_module"]), &example, &call, cx));
}
