//! `StoreContext::with_memo_bounds`: the bounds size the memos; `new` takes the default ones.

use super::{MemoBounds, StoreContext};
use crate::resolve::test_support::TempStore;

#[test]
fn the_bounds_size_the_memos() {
    let t = TempStore::new("memo-bounds");
    let ctx = StoreContext::with_memo_bounds(&t.store, t.root(), MemoBounds::none());
    let memo = ctx.memo.lock().expect("the memo");
    assert_eq!(memo.nodes_by_name.capacity, 0);
    assert!(!memo.keep_files);
    drop(memo);
    let ctx = StoreContext::new(&t.store, t.root());
    let memo = ctx.memo.lock().expect("the memo");
    assert_eq!(memo.nodes_by_name.capacity, MemoBounds::default().nodes_by_name);
    assert!(memo.keep_files);
}
