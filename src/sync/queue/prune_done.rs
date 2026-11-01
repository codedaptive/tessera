//! `prune_done`: drop the builder's finished jobs from the queue file.

use persistence_kit::{Column, Storage, StoragePredicate, TypedValue};
use queuekit::QUEUE_KIT_TABLE_NAME;

use super::builder_stream::builder_stream;
use super::BuilderQueueError;

/// Delete the builder stream's `done` rows, returning how many. QueueKit keeps every completed job and offers no
/// call to drop one (its `QueueCheckpointStore::delete` takes checkpoint rows only), so a builder that ran for a
/// year would carry every job it ever ran. The queue runs this as it opens, through PersistenceKit's row store on
/// the Kit's own table; waiting (`new`) and running (`cur`) rows are left alone.
pub(super) fn prune_done(storage: &dyn Storage) -> Result<usize, BuilderQueueError> {
    let column = |name: &str| Column::new(QUEUE_KIT_TABLE_NAME, name);
    let finished = StoragePredicate::And(vec![
        StoragePredicate::Eq(column("status"), TypedValue::Text("done".to_string())),
        StoragePredicate::Eq(column("stream_id"), TypedValue::Text(builder_stream().0)),
    ]);
    storage
        .row_store()
        .delete(QUEUE_KIT_TABLE_NAME, &finished)
        .map_err(|err| BuilderQueueError::Kit(err.to_string()))
}
