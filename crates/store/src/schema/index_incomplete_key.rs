//! `INDEX_INCOMPLETE_KEY`: the `project_metadata` key of an index's incomplete mark.

/// Present while an index job has started and not finished (server spec rule 56); its value is the start stamp in
/// milliseconds since the epoch, in decimal. `Store::begin_index_job` writes it in the job's first write;
/// `Store::finish_index_job` deletes it in the same write that raises the write count (`WRITE_COUNT_KEY`).
pub const INDEX_INCOMPLETE_KEY: &str = "index_incomplete";
