//! `StoreContext::memo_hit`: a hit counted for the method, its calls left to `method`.

use super::StoreContext;
use crate::resolve::test_support::TempStore;

#[test]
fn a_hit_is_counted_without_a_call() {
    let t = TempStore::new("memo-hit");
    let ctx = StoreContext::new(&t.store, t.root());
    ctx.memo_hit("m");
    let counts = ctx.profile().methods["m"];
    assert_eq!((counts.calls, counts.memo_hits), (0, 1));
    assert!(ctx.profile().reads.is_empty());
}
