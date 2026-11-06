//! `StoreContext::profile`: empty on a fresh context; each trait call and the store read behind it counted.

use super::StoreContext;
use crate::resolve::context::ResolutionContext;
use crate::resolve::test_support::TempStore;

#[test]
fn a_fresh_context_has_counted_nothing() {
    let t = TempStore::new("profile-fresh");
    let ctx = StoreContext::new(&t.store, t.root());
    assert_eq!(ctx.profile(), Default::default());
}

#[test]
fn each_call_counts_the_method_and_its_reads() {
    let t = TempStore::new("profile-calls");
    let ctx = StoreContext::new(&t.store, t.root());
    ctx.get_nodes_by_name("a");
    ctx.get_nodes_by_name("b");
    ctx.read_file("missing.ts");
    ctx.get_supertype_nodes("nobody");
    let profile = ctx.profile();
    assert_eq!(profile.methods["get_nodes_by_name"].calls, 2);
    assert_eq!(profile.reads["nodes_by_name"].calls, 2);
    assert_eq!(profile.methods["read_file"].calls, 1);
    assert_eq!(profile.reads["disk:read_file"].calls, 1);
    assert_eq!(profile.reads["edges_out"].calls, 1);
    assert!(!profile.reads.contains_key("node_by_id"), "no edge, no target read");
}
