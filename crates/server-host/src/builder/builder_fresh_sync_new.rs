//! `BuilderFreshSync::new`.

use super::{BuilderFreshSync, ProjectBuilder};

impl<'a> BuilderFreshSync<'a> {
    /// A fresh-sync handle that syncs through `builder`.
    pub fn new(builder: &'a dyn ProjectBuilder) -> BuilderFreshSync<'a> {
        BuilderFreshSync { builder }
    }
}
