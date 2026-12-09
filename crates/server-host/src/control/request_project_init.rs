//! Asking the machine server's builder to initialize one root.
//!
//! Owed no unit test of its own beyond `routed_write_result_tests`: everything else it does needs a real server,
//! which crates/tessera/tests/cli/no_cli_index_open.rs (`zit_no_cli_command_opens_the_index_the_server_answers`)
//! runs.

use super::control_request::control_request;
use super::routed_write_result::routed_write_result;
use super::ControlFailure;
use ::builder::InitAnswer;
use serde_json::json;
use std::path::Path;

/// The builder's `InitAnswer` for `root` in the data folder `folder` (the CLI's raw `CODEGRAPH_DIR`, the key left
/// out when None) from the machine server of `state_dir` (`control_request`, which reaches or starts it, its notices
/// on stderr when `print_notices`): one `codegraph/indexWrite` `{op: "init", root, folder}` request, answered when
/// the build is done. Err is `control_request`'s (the builder's error message, such as a rebuild in progress, is
/// `Failed`), `routed_write_result`'s, or `Failed` when the routed result is not an `InitAnswer`.
pub fn request_project_init(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
    print_notices: bool,
) -> Result<InitAnswer, ControlFailure> {
    let mut params = json!({"op": "init", "root": root});
    if let Some(folder) = folder {
        params["folder"] = json!(folder);
    }
    let result = routed_write_result(control_request(state_dir, "codegraph/indexWrite", "init", params, print_notices)?, "init")?;
    serde_json::from_value(result)
        .map_err(|_| ControlFailure::Failed("the CodeGraph server's init reply is not an init answer".to_string()))
}
