//! `FakeProject` as a `ProjectHandle`.

use super::{FakeProject, ProjectHandle};
use std::path::Path;

impl ProjectHandle for FakeProject {
    fn root(&self) -> &Path {
        &self.root
    }
}
