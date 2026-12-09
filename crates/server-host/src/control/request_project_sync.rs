//! Asking the machine server's builder to sync one worktree.
//!
//! Owed no unit test of its own beyond `sync_reply_answer_tests`: everything else it does needs a real server,
//! which crates/tessera/tests/cli/no_cli_index_open.rs and crates/tessera/tests/validation/server/index_commands.rs
//! run.

use super::control_request::control_request;
use super::sync_reply_answer::sync_reply_answer;
use super::ControlFailure;
use ::builder::SyncAnswer;
use serde_json::json;
use std::path::Path;

/// The builder's `SyncAnswer` for `root` in its data folder `folder` (the CLI's raw `CODEGRAPH_DIR`, the key left
/// out when None) from the machine server of `state_dir` (`control_request`, which reaches or starts it, its notices
/// on stderr when `print_notices`): one `codegraph/indexWrite` `{op: "sync", root, folder}` request; the sync itself
/// has no timeout. Err is `control_request`'s (the server's error message, such as a held writer lock, is
/// `Failed`), or `sync_reply_answer`'s for the reply's result.
pub fn request_project_sync(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
    print_notices: bool,
) -> Result<SyncAnswer, ControlFailure> {
    let mut params = json!({"op": "sync", "root": root});
    if let Some(folder) = folder {
        params["folder"] = json!(folder);
    }
    sync_reply_answer(control_request(state_dir, "codegraph/indexWrite", "sync", params, print_notices)?)
}
