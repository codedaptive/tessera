//! How the open-project table opens a project from a named data folder.

use super::ProjectHandle;
use std::path::Path;
use std::sync::Arc;

/// Opens the project at a canonical root from the data folder named by the second argument (a plain folder name,
/// as `CODEGRAPH_DIR` carries it), or says why it cannot (the message is the caller's answer). Shared by every
/// session of a server, so it is `Send + Sync`.
pub type ProjectOpenerIn =
    Arc<dyn Fn(&Path, &str) -> Result<Arc<dyn ProjectHandle>, String> + Send + Sync>;
