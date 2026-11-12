//! An owning unit-test service with event-driven writer teardown.

use super::super::BuilderService;

/// Declare after repository guards. Drop waits for the runner's end event, then releases its holds.
/// Residual limit: Drop waits up to 60 s for runner end after stop returns; stop's own 60 s grace comes first only
/// when the test did not stop the service. A writer stuck past that can outlive its tree; that fails the test.
pub(crate) struct TestService(pub(crate) BuilderService);
