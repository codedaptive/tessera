//! Construct the filesystem context from the run's discovered file list.

use std::path::Path;

use super::DetectionContext;

impl<'a> DetectionContext<'a> {
    pub(in crate::sync) fn new(root: &'a Path, files: &'a [String]) -> Self {
        Self { root, files }
    }
}
