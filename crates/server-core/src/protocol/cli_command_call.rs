//! What a `CliCommand` is given to answer one request.

use super::{CliCommandRequest, FreshSync};
use crate::projects::OpenProjects;
use std::sync::Arc;

/// One `codegraph/cliCommand` request as the server hands it to its command: the request, the server's
/// open-project table to open the request's index root from, and the session's fresh-sync handle for a command
/// that syncs before it answers (`checkpoint --fresh`), `None` when the server has no builder.
pub struct CliCommandCall<'a> {
    pub request: &'a CliCommandRequest,
    pub projects: Arc<OpenProjects>,
    pub fresh_sync: Option<&'a dyn FreshSync>,
}
