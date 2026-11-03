//! Property lookup on the strict JSON arena, with JSON.parse's last-definition-wins rule.

use crate::extract::liquid::json::JsonKind;

pub(super) fn config_property(object: &JsonKind, key: &str) -> Option<usize> {
    let JsonKind::Object(properties) = object else { return None };
    properties.iter().rev().find_map(|(name, value)| {
        name.iter().copied().eq(key.encode_utf16()).then_some(*value)
    })
}
