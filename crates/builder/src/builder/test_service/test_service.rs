//! An owning unit-test service with event-driven writer teardown.

use super::super::BuilderService;

/// Declare after repository guards. Drop waits for the runner's end event, then releases its holds.
/// Residual limit: a writer stuck beyond a 60 s end wait (stop's, then Drop's) can outlive its tree; that fails the test.
pub(crate) struct TestService(pub(crate) BuilderService);
