//! `is_swift_raw_value_type`: is a name a stdlib raw-value type?

use super::swift_raw_value_types::SWIFT_RAW_VALUE_TYPES;

/// Whether `name` is in `SWIFT_RAW_VALUE_TYPES`.
pub(crate) fn is_swift_raw_value_type(name: &str) -> bool {
    SWIFT_RAW_VALUE_TYPES.contains(&name)
}
