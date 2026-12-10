//! `close_released_store`: close a released hold's index when no other handle to it is left.

use std::sync::Arc;

use super::service_shared::ServiceShared;
use ::store::Store;

/// Closes the index `store` of `root` that a release took out of its hold, and returns whether it is closed: true
/// when there was no store, or when this was its last handle and it was closed here (a close error is logged); false
/// when another handle keeps it open, which is logged, and the index closes when that handle goes.
pub(super) fn close_released_store(shared: &ServiceShared, root: &str, store: Option<Arc<Store>>) -> bool {
    match store.map(Arc::try_unwrap) {
        Some(Ok(store)) => {
            if let Err(e) = store.close() {
                shared.log(&format!("closing the index of {root}: {e}"));
            }
            true
        }
        Some(Err(_)) => {
            shared.log(&format!("the index of {root} is still open elsewhere; it closes when that ends"));
            false
        }
        None => true,
    }
}
