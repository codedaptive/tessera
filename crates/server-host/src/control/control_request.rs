//! One request on the codegraph CLI's control connection to the machine server, its progress reports ignored.

use super::control_request_with_progress::control_request_with_progress;
use super::ControlFailure;
use serde_json::Value;
use std::path::Path;

/// The `result` of the request `method` with `params` and `id` on the machine server of `state_dir`:
/// `control_request_with_progress`'s, with any progress report the server sends before the reply dropped. Err:
/// that function's.
pub(super) fn control_request(
    state_dir: &Path,
    method: &str,
    id: &str,
    params: Value,
    print_notices: bool,
) -> Result<Value, ControlFailure> {
    control_request_with_progress(state_dir, method, id, params, print_notices, &mut |_| {})
}
