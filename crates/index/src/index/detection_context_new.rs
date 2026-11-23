//! Construct the filesystem context from the run's discovered file list.

use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::Path;

use super::DetectionContext;

impl<'a> DetectionContext<'a> {
    pub fn new(root: &'a Path, files: &'a [String]) -> Self {
        Self { root, files, probed: RefCell::new(BTreeSet::new()) }
    }
}
