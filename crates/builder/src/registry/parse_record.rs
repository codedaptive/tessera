//! Reading one record's text (fork 4fdda779 project-registry.ts:103-117, with the root check of :276-280).

use super::RegisteredProject;
use serde_json::Value;

/// The record in `text` when it is one for `canonical_root`; None when it does not parse, a field is missing or of
/// the wrong type, or it names another root. As the fork's `isRecord`: `commonDir` must be present (null or a
/// string), and `seedNonce` absent or a string, so a present null is rejected rather than read as absent.
pub fn parse_record(text: &str, canonical_root: &str) -> Option<RegisteredProject> {
    let value: Value = serde_json::from_str(text).ok()?;
    let fields = value.as_object()?;
    if !fields.contains_key("commonDir") || fields.get("seedNonce").is_some_and(Value::is_null) {
        return None;
    }
    let rec: RegisteredProject = serde_json::from_value(value).ok()?;
    (rec.root == canonical_root).then_some(rec)
}
