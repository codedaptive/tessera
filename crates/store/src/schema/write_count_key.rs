//! `WRITE_COUNT_KEY`: the `project_metadata` key of an index's write count.

/// Its value is the number of index jobs (cold build, sync, catch-up, fold) finished on this index, in decimal
/// (server spec rule 52). It starts at 0 and an index without the row reads 0. `Store::finish_index_job` raises it by
/// one in the same write as the job's finishing rows; `Store::write_count` reads it.
pub const WRITE_COUNT_KEY: &str = "write_count";
