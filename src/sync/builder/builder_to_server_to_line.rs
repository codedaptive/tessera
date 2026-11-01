//! `BuilderToServer::to_line`: one message for the wire.

use super::BuilderToServer;

impl BuilderToServer {
    /// The message as one line of JSON, newline-terminated (a string inside it carries its newlines escaped).
    pub fn to_line(&self) -> String {
        let mut line = serde_json::to_string(self).unwrap_or_default();
        line.push('\n');
        line
    }
}
