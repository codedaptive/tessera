//! `WRITER_BUSY_TIMEOUT_SECS`: how long the writer waits for SQLite's lock.

/// Readers take no write lock, so only a second writer holds it for long, and the builder is the only writer: a long
/// wait is a stuck process, not contention.
pub(super) const WRITER_BUSY_TIMEOUT_SECS: f64 = 30.0;
