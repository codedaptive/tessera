//! `Session::with_control_client`.

use super::Session;

impl Session {
    /// The session marked as the codegraph CLI's control connection (`control` true) or not; only a control
    /// session is answered `codegraph/indexWrite`, `codegraph/cliToolCall` and `codegraph/cliCommand`.
    pub fn with_control_client(mut self, control: bool) -> Session {
        self.control_client = control;
        self
    }
}
