//! Asking the machine server's builder to remove one root's data folder.
//!
//! Owed no unit test of its own beyond `routed_write_result_tests`: everything else it does needs a real server,
//! which crates/tessera/tests/cli/no_cli_index_open.rs (`zit_no_cli_command_opens_the_index_the_server_answers`)
//! runs.

use super::control_request::control_request;
use super::routed_write_result::routed_write_result;
use super::ControlFailure;
use serde_json::{json, Value};
use std::path::Path;

/// Whether the builder removed `root`'s data folder `folder` (the CLI's raw `CODEGRAPH_DIR`, the key left out when
/// None), from the machine server of `state_dir` (`control_request`, which reaches or starts it, its notices on
/// stderr when `print_notices`): one `codegraph/indexWrite` `{op: "uninit", root, folder}` request. Err is
/// `control_request`'s (the builder's refusal, such as a rebuild in progress or a held writer lock, is `Failed`,
/// and nothing was deleted), `routed_write_result`'s, or `Failed` when the routed result has no `removed` flag.
pub fn request_project_uninit(
    state_dir: &Path,
    root: &Path,
    folder: Option<&str>,
    print_notices: bool,
) -> Result<bool, ControlFailure> {
    let mut params = json!({"op": "uninit", "root": root});
    if let Some(folder) = folder {
        params["folder"] = json!(folder);
    }
    let result = routed_write_result(control_request(state_dir, "codegraph/indexWrite", "uninit", params, print_notices)?, "uninit")?;
    result.get("removed").and_then(Value::as_bool)
        .ok_or_else(|| ControlFailure::Failed("the CodeGraph server's uninit reply is not a removal answer".to_string()))
}
