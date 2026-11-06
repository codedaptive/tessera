//! Preserve explicit stop calls in unit tests of the service API.

use std::ops::DerefMut;

use super::super::BuilderService;
use super::TestService;

impl DerefMut for TestService {
    fn deref_mut(&mut self) -> &mut BuilderService {
        &mut self.0
    }
}
