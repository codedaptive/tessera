//! `BuilderFreshSync::new`.

use super::{BuilderFreshSync, ProjectBuilder};
use std::sync::Arc;

impl BuilderFreshSync {
    /// A fresh-sync handle that syncs through `builder`.
    pub fn new(builder: Arc<dyn ProjectBuilder>) -> BuilderFreshSync {
        BuilderFreshSync { builder }
    }
}
