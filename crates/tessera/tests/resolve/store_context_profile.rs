//! `StoreContext::profile` over a real store: each trait call and the store read behind it counted. Moved from
//! crates/resolve-base/src/store_context/store_context_profile_tests.rs (Orc #11685).

use ::resolve_base::context::ResolutionContext;
use ::resolve_base::store_context::StoreContext;
use ::resolve_base::test_support::TempStore;

#[test]
fn rit_each_call_counts_the_method_and_its_reads() {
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
    assert!(
        !profile.reads.contains_key("node_by_id"),
        "no edge, no target read"
    );
}
