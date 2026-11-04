//! `FrameworkRegistry::get`.

use super::{FrameworkRegistry, FrameworkResolver};
use std::sync::Arc;

impl FrameworkRegistry {
    pub fn get(&self, name: &str) -> Option<Arc<dyn FrameworkResolver>> {
        self.resolvers
            .iter()
            .find(|resolver| resolver.name() == name)
            .cloned()
    }
}
