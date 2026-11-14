//! `OrphansError` from `StoreError`: a failed index read is `OrphansError::Store`.

use super::OrphansError;
use store::StoreError;

impl From<StoreError> for OrphansError {
    fn from(err: StoreError) -> Self {
        Self::Store(err)
    }
}
