//! Borrow the unit-test service's production API.

use std::ops::Deref;

use super::super::BuilderService;
use super::TestService;

impl Deref for TestService {
    type Target = BuilderService;

    fn deref(&self) -> &BuilderService {
        &self.0
    }
}
