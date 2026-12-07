//! What a `CliCommand` is given to answer one request.

use super::{CliCommandRequest, FreshSync};
use crate::projects::OpenProjects;
use std::path::PathBuf;
use std::sync::Arc;

/// One `codegraph/cliCommand` request as the server hands it to its command: the request, the index root the
/// server picked for it, the server's open-project table to open that root from, and the session's fresh-sync
/// handle for a command that syncs before it answers (`checkpoint --fresh`), `None` when the server has no builder.
pub struct CliCommandCall<'a> {
    pub request: &'a CliCommandRequest,
    /// The root of the initialized index the server picked from the request's `start`.
    pub index_root: PathBuf,
    pub projects: Arc<OpenProjects>,
    pub fresh_sync: Option<Arc<dyn FreshSync>>,
}
