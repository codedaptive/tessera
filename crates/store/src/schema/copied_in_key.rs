//! `COPIED_IN_KEY`: the `project_metadata` key of an index's copied-in mark.

/// Present while an index copied in from a sibling has not finished its catch-up (server spec rule 55): its answers
/// name the sibling's state until then. Its value is the stamp it was set at, in milliseconds since the epoch, in
/// decimal. `Store::mark_copied_in` writes it; the first finished job deletes it (`Store::finish_index_job`,
/// `Store::finish_index_job_removing`), as does `Store::record_caught_up`.
pub const COPIED_IN_KEY: &str = "copied_in";
