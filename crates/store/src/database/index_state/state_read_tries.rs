//! `STATE_READ_TRIES`: how many times a read of one state is tried.

/// How many times `read_one_state` reads before it answers `StateRead::Unsettled`. Small because each retry is a
/// whole re-read, and a writer that commits faster than three reads is mid-job, so the answer is incomplete anyway.
pub const STATE_READ_TRIES: usize = 3;
