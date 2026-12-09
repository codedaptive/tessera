//! Asking the machine server's builder to rebuild one root's index.
//!
//! Owed no unit test of its own beyond `routed_write_result_tests`: everything else it does needs a real server,
//! which crates/tessera/tests/cli/no_cli_index_open.rs (`zit_no_cli_command_opens_the_index_the_server_answers`)
//! runs.

use super::control_request_with_progress::control_request_with_progress;
use super::routed_write_result::routed_write_result;
use super::ControlFailure;
use ::builder::{BuildProgress, BuildAnswer};
use serde_json::json;
use std::path::Path;

/// The builder's `BuildAnswer` for a full rebuild of `root` in the data folder `folder` (the CLI's raw
/// `CODEGRAPH_DIR`, the key left out when None) from the machine server of `state_dir`
/// (`control_request_with_progress`, which reaches or starts it, its notices on stderr when `print_notices`): one
/// `codegraph/indexWrite` `{op: "index", root, folder, quiet}` request, answered when the build is done; each
/// progress report the server sends for the build reaches `progress`, in order, before the answer. `quiet` has the
/// builder leave `errors.log` alone. Err is the sentence the command prints: a `Failed` message of
/// `control_request_with_progress` (the builder's
/// error message, such as a held writer lock) or of `routed_write_result`, or that the routed result is not a
/// `BuildAnswer`. The server answers an index write with no `NOT_INITIALIZED` error, so its `NotInitialized`
/// becomes a plain sentence too and callers have no not-initialized case to handle.
pub fn request_project_index(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
    quiet: bool,
    print_notices: bool,
    progress: &mut dyn FnMut(BuildProgress),
) -> Result<BuildAnswer, String> {
    let mut params = json!({"op": "index", "root": root, "quiet": quiet});
    if let Some(folder) = folder {
        params["folder"] = json!(folder);
    }
    control_request_with_progress(state_dir, "codegraph/indexWrite", "index", params, print_notices, progress)
        .and_then(|reply| routed_write_result(reply, "index"))
        .and_then(|result| serde_json::from_value(result)
            .map_err(|_| ControlFailure::Failed("the CodeGraph server's index reply is not a build answer".to_string())))
        .map_err(|failure| match failure {
            ControlFailure::Failed(message) => message,
            ControlFailure::NotInitialized => format!("the CodeGraph server answered that {} is not initialized", root.display()),
        })
}
