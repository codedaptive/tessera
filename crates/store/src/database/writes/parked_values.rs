//! `parked_values`: the column values that park a reference.

use std::collections::BTreeMap;

use persistence_kit::TypedValue;

use ::shared::ReferenceKind;
use crate::reference_tail::reference_name_tail;

/// The `unresolved_refs` values that mark a reference failed under the tail a later sync retries it by: `status`
/// `failed`, `name_tail` the `reference_name_tail` of `reference_name` and `reference_kind`, and `module_parked` 1
/// when that tail starts with `module:`, else 0.
pub(in crate::database) fn parked_values(
    reference_name: &str,
    reference_kind: ReferenceKind,
) -> BTreeMap<String, TypedValue> {
    let tail = reference_name_tail(reference_name, Some(reference_kind.as_str()));
    let parked = i64::from(tail.starts_with("module:"));
    BTreeMap::from([
        ("status".to_string(), TypedValue::Text("failed".into())),
        ("name_tail".to_string(), TypedValue::Text(tail)),
        ("module_parked".to_string(), TypedValue::Int(parked)),
    ])
}
