//! `StoreOver` and its constructor `store_over`: the blast walk's queries over the index's read traits (fork
//! store.ts `storeOver`). The queries are in `store_over_blast_store`.

use store::{EdgeReads, NodeReads};

/// `BlastStore` over borrowed node and edge reads. It owns nothing: dropping it leaves the reads open.
pub struct StoreOver<'a, R: ?Sized> {
    pub(super) reads: &'a R,
}

/// The blast walk's queries over `reads`, which stays the caller's.
pub fn store_over<R: NodeReads + EdgeReads + ?Sized>(reads: &R) -> StoreOver<'_, R> {
    StoreOver { reads }
}
