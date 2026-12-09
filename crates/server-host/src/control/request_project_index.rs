//! Asking the machine server's builder to rebuild one root's index.
//!
//! Owed no unit test of its own beyond `routed_write_result_tests`: everything else it does needs a real server,
//! which crates/tessera/tests/cli/no_cli_index_open.rs (`zit_no_cli_command_opens_the_index_the_server_answers`)
//! runs.

use super::control_request::control_request;
use super::routed_write_result::routed_write_result;
use super::ControlFailure;
use ::builder::BuildAnswer;
use serde_json::json;
use std::path::Path;

/// The builder's `BuildAnswer` for a full rebuild of `root` in the data folder `folder` (the CLI's raw
/// `CODEGRAPH_DIR`, the key left out when None) from the machine server of `state_dir` (`control_request`, which
/// reaches or starts it, its notices on stderr when `print_notices`): one `codegraph/indexWrite`
/// `{op: "index", root, folder, quiet}` request, answered when the build is done; `quiet` has the builder leave
/// `errors.log` alone. Err is `control_request`'s (the builder's error message, such as a held writer lock, is
/// `Failed`), `routed_write_result`'s, or `Failed` when the routed result is not a `BuildAnswer`.
pub fn request_project_index(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
    quiet: bool,
    print_notices: bool,
) -> Result<BuildAnswer, ControlFailure> {
    let mut params = json!({"op": "index", "root": root, "quiet": quiet});
    if let Some(folder) = folder {
        params["folder"] = json!(folder);
    }
    let result = routed_write_result(control_request(state_dir, "codegraph/indexWrite", "index", params, print_notices)?, "index")?;
    serde_json::from_value(result)
        .map_err(|_| ControlFailure::Failed("the CodeGraph server's index reply is not a build answer".to_string()))
}
