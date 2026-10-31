//! The opener of the stand-in project.

use super::{FakeProject, ProjectHandle, ProjectOpener};
use std::path::Path;
use std::sync::Arc;

/// An opener that opens any root as a `FakeProject`: the server's opener until the store lane's arrives.
pub fn open_fake_project() -> ProjectOpener {
    Arc::new(|root: &Path| {
        Ok(Arc::new(FakeProject {
            root: root.to_path_buf(),
        }) as Arc<dyn ProjectHandle>)
    })
}
