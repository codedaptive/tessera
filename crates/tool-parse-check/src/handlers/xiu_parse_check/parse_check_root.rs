//! `parse_check_root`: the project root whose language mappings a parse check reads.
//!
//! No sibling test file: it probes the filesystem for an initialized index, so the crate's ZIT
//! (`tests/parse_check/xiu_parse_check.rs`) covers it, for real.

use ::server_core::anchor::{index_root_admission, select_index_root_for_call};
use ::server_core::protocol::{ToolCall, ToolResult};
use std::path::{Path, PathBuf};

/// The index root the call is answered from, picked as a project tool picks it: `cli_index_root` when the CLI
/// chose one, else `select_index_root_for_call` on `projectPath`. An index outside the session's repository is
/// refused with `index_root_admission`'s guidance as the `Err`. With no index, `projectPath` itself is the root,
/// since the check needs only the project's codegraph.json, not an index.
pub(crate) fn parse_check_root(
    call: &ToolCall,
    has_builder: bool,
    cli_index_root: Option<&Path>,
) -> Result<PathBuf, ToolResult> {
    let root = match cli_index_root {
        Some(root) => Some(root.to_path_buf()),
        None => select_index_root_for_call(&call.project_path, has_builder),
    };
    let Some(root) = root else {
        return Ok(call.project_path.clone());
    };
    match index_root_admission(&call.anchor, &root) {
        Some(refusal) => Err(ToolResult::text(refusal)),
        None => Ok(root),
    }
}
