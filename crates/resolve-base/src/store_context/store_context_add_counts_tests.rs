//! `StoreContext::add_counts`: a call lands in the method or the read table, never both.

use std::time::Instant;

use super::StoreContext;
use crate::resolve::test_support::TempStore;

#[test]
fn a_call_lands_in_its_own_table() {
    let t = TempStore::new("add-counts");
    let ctx = StoreContext::new(&t.store, t.root());
    ctx.add_counts("m", true, Instant::now());
    ctx.add_counts("m", true, Instant::now());
    ctx.add_counts("r", false, Instant::now());
    let profile = ctx.profile();
    assert_eq!(profile.methods["m"].calls, 2);
    assert_eq!(profile.reads["r"].calls, 1);
    assert!(!profile.methods.contains_key("r"));
    assert!(!profile.reads.contains_key("m"));
}
