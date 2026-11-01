//! `StoreContext::method`: the body's value passed through, the call counted as a method.

use super::StoreContext;
use crate::resolve::test_support::TempStore;

#[test]
fn the_value_passes_through_and_the_call_is_counted() {
    let t = TempStore::new("method");
    let ctx = StoreContext::new(&t.store, t.root());
    assert_eq!(ctx.method("m", || 7), 7);
    ctx.method("m", || ());
    let profile = ctx.profile();
    assert_eq!(profile.methods["m"].calls, 2);
    assert_eq!(profile.methods["m"].memo_hits, 0);
    assert!(profile.reads.is_empty());
}
