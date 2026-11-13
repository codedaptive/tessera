//! One graph edge as the CLI prints it: the fork's row object with provenance always present.

use ::shared::Edge;
use serde_json::{json, Value};

/// The edge's own fields in declaration order, then `provenance` last: its string, or null when unset.
///
/// The fork's `rowToEdge` always sets `provenance` (null for a NULL column), while `Edge` omits it when
/// `None`. `Edge` declares `provenance` last, so inserting it keeps it last whether or not serde wrote it.
pub(super) fn cli_edge(edge: &Edge) -> Value {
    let mut value = json!(edge);
    if let Value::Object(fields) = &mut value {
        fields.insert("provenance".into(), json!(edge.provenance));
    }
    value
}
