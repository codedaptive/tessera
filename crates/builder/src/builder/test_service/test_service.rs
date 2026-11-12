//! An owning unit-test service with event-driven writer teardown.

use super::super::BuilderService;

/// Declare after repository guards. Drop stops the service, waits for stop's teardown to end (`await_teardown`: its
/// holds released), then for the runner's end event.
/// Residual limit: each wait lasts up to 60 s after stop returns; stop's own 60 s grace comes first only when the
/// test did not stop the service. A writer stuck past that can outlive its tree; that fails the test.
pub(crate) struct TestService(pub(crate) BuilderService);
