use std::error::Error;

use crate::store::StoreError;
use crate::sync::ProjectIndexError;

#[test]
fn the_original_store_error_is_the_source() {
    let error = ProjectIndexError {
        error: StoreError::ReadOnly,
        warnings: vec![],
    };
    let source = error.source().unwrap();
    assert!(matches!(
        source.downcast_ref::<StoreError>(),
        Some(StoreError::ReadOnly)
    ));
}
