//! `QueueClock`: the time the builder queue decides by.

/// Milliseconds since the Unix epoch. The queue reads time only through this, so a test moves time by hand: it
/// orders jobs written in one millisecond, and holds a retry until its backoff has passed.
pub trait QueueClock: Send + Sync {
    fn now_ms(&self) -> u64;
}
