//! An owning unit-test service with event-driven writer teardown.

use super::super::BuilderService;

/// Declare after repository guards. Drop waits for the runner's end event, then releases its holds.
/// Residual limit: a writer stuck beyond the 60 s teardown ceiling can outlive its tree; that timeout fails the test.
pub(crate) struct TestService(pub(crate) BuilderService);
