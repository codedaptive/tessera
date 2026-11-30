//! `delete_uncarried_vocab_names`: the delete step of a vocabulary prune.

use std::collections::{BTreeSet, HashSet};

use persistence_kit::{RowStore, StoragePredicate};

use crate::database::base::store_error::StoreError;
use crate::database::query::projected::projected;
use crate::database::query::text_column::text_column;
use crate::database::query::text_in_chunks::text_in_chunks;

/// Delete from `rows` every `name_segment_vocab` row whose name is not in `carried`. The Kit has no subquery, so the
/// vocabulary's names are read and compared here, and the missing names deleted with chunked `IN` lists
/// (`text_in_chunks`). The caller runs it inside its write transaction.
pub(in crate::database) fn delete_uncarried_vocab_names(
    rows: &dyn RowStore,
    carried: &HashSet<&str>,
) -> Result<(), StoreError> {
    let vocab = projected(rows, "name_segment_vocab", &["name"], &StoragePredicate::IsTrue)?;
    let names = vocab.iter().map(|row| text_column(row, "name")).collect::<Result<BTreeSet<_>, _>>()?;
    let missing: Vec<&str> = names.into_iter().filter(|name| !carried.contains(name)).collect();
    for predicate in text_in_chunks("name_segment_vocab", "name", &missing) {
        rows.delete("name_segment_vocab", &predicate).map_err(StoreError::Kit)?;
    }
    Ok(())
}
