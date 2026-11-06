//! `StoreContext::read`: the read's value passed through, the call counted as a read, inside a method or not.

use super::StoreContext;
use crate::resolve::test_support::TempStore;

#[test]
fn reads_are_counted_apart_from_the_method_that_makes_them() {
    let t = TempStore::new("read");
    let ctx = StoreContext::new(&t.store, t.root());
    let value = ctx.method("m", || ctx.read("r", || 7) + ctx.read("r", || 1));
    assert_eq!(value, 8);
    let profile = ctx.profile();
    assert_eq!(profile.reads["r"].calls, 2);
    assert_eq!(profile.reads["r"].memo_hits, 0);
    assert_eq!(profile.methods["m"].calls, 1);
}
