//! `Store::park_references_by_key`: mark references named by their identifying columns failed, under the tail a
//! later sync retries them by.

use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::keys::ReferenceKey;
use crate::database::writes::parked_values::parked_values;
use crate::database::writes::reference_key_rows::reference_key_rows;

impl Store {
    /// Mark every `unresolved_refs` row each of `keys` names failed, in one transaction; the key-named twin of
    /// `park_references`, with the same values (`parked_values`). The table has no unique constraint on the key's
    /// columns (S-120), so a key parks all its identical duplicate rows together, and a sibling with any key column
    /// different is not parked. Returns the number of rows changed.
    pub fn park_references_by_key(&self, keys: &[ReferenceKey]) -> Result<usize, StoreError> {
        self.write_transaction(|rows| {
            let mut changed = 0;
            for key in keys {
                let values = parked_values(&key.reference_name, key.reference_kind);
                changed += rows
                    .update("unresolved_refs", values, &reference_key_rows(key))
                    .map_err(StoreError::Kit)?;
            }
            Ok(changed)
        })
    }
}
