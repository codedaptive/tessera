//! `insert_name_segments`: write one name's rows of the segment vocabulary.

use std::collections::BTreeMap;

use persistence_kit::{RowStore, TypedValue};

use crate::database::base::store_error::StoreError;
use crate::database::overlay::insert_or_ignore::insert_or_ignore;

/// One `name_segment_vocab` row per segment `split_identifier_segments` gives for `name`, on `rows` (the caller's
/// transaction), each kept once: a pair already stored is left as it is (`insert_or_ignore`, the fork's
/// `INSERT OR IGNORE`, queries.ts:853). A name with no segments writes nothing. Which kinds of node get here is the
/// caller's question (`is_segmentable_kind`).
pub(in crate::database) fn insert_name_segments(rows: &dyn RowStore, name: &str) -> Result<(), StoreError> {
    for segment in name_segments::split_identifier_segments(name) {
        let values = BTreeMap::from([
            ("segment".to_string(), TypedValue::Text(segment)),
            ("name".to_string(), TypedValue::Text(name.to_string())),
        ]);
        insert_or_ignore(rows, "name_segment_vocab", values)?;
    }
    Ok(())
}
