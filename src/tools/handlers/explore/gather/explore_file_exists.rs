//! Missing path pins are ordinary misses; failed filesystem probes are not.
use crate::server::projects::ProjectHandle;
use crate::tools::{project::IndexedProject, disk::path_within_root};
pub(crate) fn explore_file_exists(project: &IndexedProject, path: &str) -> Result<bool, String> {
    match std::fs::metadata(project.root().join(path)) {
        Ok(meta) => Ok(meta.is_file() && path_within_root(project.root(), path).is_some()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(format!("checking source `{path}`: {error}")),
    }
}
