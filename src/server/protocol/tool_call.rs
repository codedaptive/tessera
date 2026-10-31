//! What a tool receives for one `tools/call`.

use crate::server::anchor::RepoAnchor;
use serde_json::{Map, Value};
use std::path::PathBuf;

/// One call as the session hands it to a `Tool`, after the guard has passed it.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolCall {
    /// The call's `projectPath`, absolute: resolved against the session's launch directory, inside the anchor.
    pub project_path: PathBuf,
    /// The session's focus: normalised directories relative to the repository root, empty for none. A tool
    /// resolves them against the root of the worktree its index belongs to, so one spelling holds in every
    /// worktree of the repository.
    pub focus: Vec<String>,
    /// The call's wire arguments with `projectPath` replaced by `project_path` (so every layer below sees one
    /// spelling) and the fork's internal session keys removed (a client cannot set them).
    pub args: Map<String, Value>,
    /// The session's anchor, for the admission check of the index a call is answered from
    /// (`server::anchor::index_root_admission`).
    pub anchor: RepoAnchor,
}
