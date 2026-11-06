//! `BUILDER_LEASE_TTL`: the builder's crash-recovery window.

use std::time::Duration;

/// A 3 s crash-recovery window allows a dead builder's lease to age within the client's worst-case 5 s restart
/// backoff, supporting the fork's 8 s up wait. `builder.pid` serializes cooperating builder processes even if a live
/// builder's lease lapses; the in-process guard refuses another local open. Callers outside `run_builder` must hold
/// `builder.pid`.
pub const BUILDER_LEASE_TTL: Duration = Duration::from_secs(3);
