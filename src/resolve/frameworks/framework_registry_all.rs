//! `FrameworkRegistry::all`.

use super::{FrameworkRegistry, FrameworkResolver};
use std::sync::Arc;

impl FrameworkRegistry {
    pub fn all(&self) -> Vec<Arc<dyn FrameworkResolver>> {
        self.resolvers.clone()
    }
}
