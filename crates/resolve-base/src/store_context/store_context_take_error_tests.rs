//! `StoreContext::take_error`: nothing until a read fails; then the kept error, once.

use super::StoreContext;
use crate::resolve::test_support::TempStore;
use crate::store::StoreError;

#[test]
fn the_kept_error_is_taken_once() {
    let t = TempStore::new("take-error");
    let ctx = StoreContext::new(&t.store, t.root());
    assert!(ctx.take_error().is_none());
    let _: Vec<String> = ctx.keep(Err(StoreError::ReadOnly));
    assert!(matches!(ctx.take_error(), Some(StoreError::ReadOnly)));
    assert!(ctx.take_error().is_none());
}
