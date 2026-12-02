//! `server_pid_value`: the `serverPid` field of a builder's `builder.pid` record.

/// `Some(n)` is the JSON number `n`; `None` is JSON `null`.
pub(super) fn server_pid_value(pid: Option<u32>) -> serde_json::Value {
    pid.map_or(serde_json::Value::Null, serde_json::Value::from)
}
