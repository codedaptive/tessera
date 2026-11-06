//! `StoreContext::keep`: a value passes through; an error answers empty and only the first one is kept.

use super::StoreContext;
use crate::resolve::test_support::TempStore;
use crate::store::StoreError;

#[test]
fn a_value_passes_and_the_first_error_is_kept() {
    let t = TempStore::new("keep");
    let ctx = StoreContext::new(&t.store, t.root());
    assert_eq!(ctx.keep(Ok(vec![1, 2])), [1, 2]);
    assert!(ctx.take_error().is_none());
    let empty: Vec<String> = ctx.keep(Err(StoreError::ReadOnly));
    assert!(empty.is_empty());
    let none: Option<String> = ctx.keep(Err(StoreError::NoIndex {
        path: "second".into(),
    }));
    assert!(none.is_none());
    assert!(matches!(ctx.take_error(), Some(StoreError::ReadOnly)));
}
