//! `STATE_READ_TRIES`: how many times a read of one state is tried.
//! No sibling test: a constant. `read_settled_retries_only_while_the_stamps_move` (`read_settled_tests.rs`) proves
//! a read that always moves is run three times.

/// How many times `read_one_state` reads before it answers `StateRead::Unsettled`. Small because each retry is a
/// whole re-read, and a writer that commits faster than three reads is most likely mid-job, so the answer would most
/// likely be incomplete anyway.
pub const STATE_READ_TRIES: usize = 3;
