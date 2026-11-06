//! `kind_name`: a job kind's name as the queue file and `builder.log` write it.

use crate::sync::JobKind;

/// The kind's serde name (`cold-build`, `watch-sync`, ...), the fork's `JobKind` string.
pub(super) fn kind_name(kind: JobKind) -> String {
    serde_json::to_value(kind)
        .ok()
        .and_then(|value| value.as_str().map(str::to_string))
        .unwrap_or_default()
}
