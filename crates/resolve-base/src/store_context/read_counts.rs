//! `ReadCounts`: how often one read ran and how long it took.

/// One read's counts over a `StoreContext`'s life: a `ResolutionContext` method, or a store or disk read behind one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ReadCounts {
    /// Times it was called.
    pub calls: u64,
    /// Calls a memo answered without reading the store or the disk (always 0 for a store or disk read). A first call
    /// answered empty from the known-names set makes no read by name and is not one: only a remembered answer counts.
    pub memo_hits: u64,
    /// Wall time spent in it, nanoseconds, the reads it made included. A method counts its time only when called from
    /// outside the context's methods; one called inside another adds its call but no time.
    pub nanos: u128,
}
