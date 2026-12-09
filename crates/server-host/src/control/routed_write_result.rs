//! What one machine-server `codegraph/indexWrite` reply's `result` carries for an init, index or uninit.

use super::ControlFailure;
use serde_json::{json, Value};

/// The builder's answer inside one `indexWrite` reply's `result`: `routed: true` with a `result` is that value;
/// `routed: false` is `Failed` with its `reason`; anything else is `Failed` naming the reply as `what`'s.
pub(super) fn routed_write_result(mut result: Value, what: &str) -> Result<Value, ControlFailure> {
    if result["routed"] == json!(false) {
        return Err(ControlFailure::Failed(result["reason"].as_str().unwrap_or_default().to_string()));
    }
    let routed = result["routed"] == json!(true);
    result.get_mut("result").filter(|_| routed).map(Value::take)
        .ok_or_else(|| ControlFailure::Failed(format!("the CodeGraph server's {what} reply is not routed")))
}
