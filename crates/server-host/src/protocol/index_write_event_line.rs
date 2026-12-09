//! `index_write_event_line`: one build progress report as the `codegraph/indexWriteEvent` notification line.

use ::builder::BuildProgress;
use serde_json::json;

/// The `codegraph/indexWriteEvent` notification carrying `progress` (compact JSON, no newline), as the fork's CLI
/// wire streams a routed `init` or `index`'s progress to the CLI ahead of its reply:
/// `{"jsonrpc":"2.0","method":"codegraph/indexWriteEvent","params":{"event":{"kind":"progress","progress":<P>}}}`,
/// with `<P>` the report as `BuildProgress` serializes it.
pub(super) fn index_write_event_line(progress: &BuildProgress) -> String {
    json!({
        "jsonrpc": "2.0",
        "method": "codegraph/indexWriteEvent",
        "params": {"event": {"kind": "progress", "progress": progress}},
    })
    .to_string()
}
