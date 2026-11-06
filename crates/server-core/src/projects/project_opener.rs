//! How the open-project table opens a project.

use super::ProjectHandle;
use std::path::Path;
use std::sync::Arc;

/// Opens the project at a canonical root, or says why it cannot (the message is the caller's answer). Shared
/// by every session of a server, so it is `Send + Sync`.
pub type ProjectOpener = Arc<dyn Fn(&Path) -> Result<Arc<dyn ProjectHandle>, String> + Send + Sync>;
