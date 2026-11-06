//! Where a `BuilderOnDemand` stands.

use ::builder_process::BuilderClient;
use std::sync::Arc;

/// Not started yet, started (the client, shared so a request runs without holding the slot's lock), or stopped
/// for good.
pub(super) enum BuilderSlot {
    Idle,
    Running(Arc<BuilderClient>),
    Stopped,
}
