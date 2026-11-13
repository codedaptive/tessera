//! `SeedError` from a store error, so the seed's database steps can use `?`.

use store::StoreError;

use super::SeedError;

impl From<StoreError> for SeedError {
    fn from(error: StoreError) -> Self {
        SeedError::Store(error.to_string())
    }
}
