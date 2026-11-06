//! `StoreContext::memoized`: a miss loads and remembers, a hit answers without loading, a failed load is kept as
//! the error and not remembered, and a memo of size 0 loads every time.

use std::cell::Cell;

use super::{MemoBounds, StoreContext};
use crate::resolve::test_support::TempStore;
use crate::shared::Node;
use crate::store::StoreError;

fn named(ctx: &StoreContext<'_>, key: &str, loads: &Cell<u32>, answer: Result<Vec<Node>, StoreError>) -> Vec<Node> {
    ctx.memoized("m", key, |m| &mut m.nodes_by_name, || {
        loads.set(loads.get() + 1);
        answer
    })
}

#[test]
fn a_miss_loads_and_a_hit_answers_from_the_memo() {
    let t = TempStore::new("memoized-hit");
    let ctx = StoreContext::new(&t.store, t.root());
    let loads = Cell::new(0);
    assert!(named(&ctx, "a", &loads, Ok(Vec::new())).is_empty());
    assert!(named(&ctx, "a", &loads, Ok(Vec::new())).is_empty());
    assert_eq!(loads.get(), 1, "the second call is a hit");
    named(&ctx, "b", &loads, Ok(Vec::new()));
    assert_eq!(loads.get(), 2, "another key is a miss");
    let counts = ctx.profile().methods["m"];
    assert_eq!((counts.calls, counts.memo_hits), (3, 1));
}

#[test]
fn a_failed_load_is_kept_and_not_remembered() {
    let t = TempStore::new("memoized-error");
    let ctx = StoreContext::new(&t.store, t.root());
    let loads = Cell::new(0);
    assert!(named(&ctx, "a", &loads, Err(StoreError::ReadOnly)).is_empty());
    assert!(matches!(ctx.take_error(), Some(StoreError::ReadOnly)));
    named(&ctx, "a", &loads, Ok(Vec::new()));
    assert_eq!(loads.get(), 2, "the failure was not remembered");
    assert_eq!(ctx.profile().methods["m"].memo_hits, 0);
}

#[test]
fn with_no_memo_every_call_loads() {
    let t = TempStore::new("memoized-off");
    let ctx = StoreContext::with_memo_bounds(&t.store, t.root(), MemoBounds::none());
    let loads = Cell::new(0);
    named(&ctx, "a", &loads, Ok(Vec::new()));
    named(&ctx, "a", &loads, Ok(Vec::new()));
    assert_eq!(loads.get(), 2);
}
