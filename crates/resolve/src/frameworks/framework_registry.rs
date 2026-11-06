//! An ordered, project-owned collection of framework resolvers.

use super::FrameworkResolver;
use std::sync::Arc;

/// Registration order decides equal-confidence answers. No mutable registry is shared between projects.
pub struct FrameworkRegistry {
    pub(super) resolvers: Vec<Arc<dyn FrameworkResolver>>,
}
