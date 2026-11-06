//! Configure the project-owned framework registry.

use super::ReferenceResolver;
use crate::frameworks::FrameworkRegistry;

impl ReferenceResolver<'_> {
    pub fn with_frameworks(mut self, frameworks: FrameworkRegistry) -> Self {
        self.frameworks = frameworks;
        self.initialize();
        self
    }
}
