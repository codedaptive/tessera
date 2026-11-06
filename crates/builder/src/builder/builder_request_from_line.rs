//! `BuilderRequest::from_line`: read one request off the wire.

use super::BuilderRequest;

impl BuilderRequest {
    /// The request one JSON line holds (surrounding whitespace, the newline included, is ignored). `Err` with
    /// serde's message for a line that is not JSON, has no known `op`, or lacks a field its op needs.
    pub fn from_line(line: &str) -> Result<BuilderRequest, String> {
        serde_json::from_str(line.trim()).map_err(|e| e.to_string())
    }
}
