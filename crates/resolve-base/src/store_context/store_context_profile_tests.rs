//! `StoreContext::profile`: empty on a fresh context. The counted calls over a real store are repo integration tests
//! in crates/tessera/tests/resolve/store_context_profile.rs.

use super::StoreContext;
use crate::test_support::TempStore;

#[test]
fn a_fresh_context_has_counted_nothing() {
    let t = TempStore::new("profile-fresh");
    let ctx = StoreContext::new(&t.store, t.root());
    assert_eq!(ctx.profile(), Default::default());
}
