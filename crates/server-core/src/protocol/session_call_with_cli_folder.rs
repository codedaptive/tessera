//! `SessionCall::with_cli_folder`.

use super::SessionCall;

impl<'a> SessionCall<'a> {
    /// The same session context, now carrying the data folder the CLI's raw `CODEGRAPH_DIR` names (`None` when the
    /// CLI had it unset).
    pub fn with_cli_folder(self, folder: Option<&'a str>) -> SessionCall<'a> {
        SessionCall { cli_folder: folder, ..self }
    }
}
