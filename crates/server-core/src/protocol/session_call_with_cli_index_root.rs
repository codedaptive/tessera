//! `SessionCall::with_cli_index_root`.

use super::SessionCall;
use std::path::Path;

impl<'a> SessionCall<'a> {
    /// The same session context, now carrying the index root the CLI command chose.
    pub fn with_cli_index_root(self, root: &'a Path) -> SessionCall<'a> {
        SessionCall { cli_index_root: Some(root), ..self }
    }
}
