//! `next_supertype_generation`: a fresh supertype generation number.

use std::sync::atomic::{AtomicU64, Ordering};

/// The last number handed out, shared by every context in the process.
static COUNTER: AtomicU64 = AtomicU64::new(0);

/// A supertype generation no earlier call returned: process-wide, increasing, never 0 (0 is the trait default, which
/// no real context reports). Contexts take one whenever their supertype answers may have changed, so two contexts, or
/// one context before and after a change, never share a number (the fork's `supertypeGen`, index.ts:420).
pub(crate) fn next_supertype_generation() -> u64 {
    COUNTER.fetch_add(1, Ordering::Relaxed) + 1
}
