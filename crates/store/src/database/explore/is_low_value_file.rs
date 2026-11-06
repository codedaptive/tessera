//! `is_low_value_file`: the fork's wide non-production and generated-file exclusion.

use ::shared::is_generated_file;
use ::shared::is_test_file;
use std::collections::BTreeSet;

/// Indexed generated content, the shared wide test/example filter, singular `__test__/`, or generated path.
pub(in crate::store::database) fn is_low_value_file(
    path: &str,
    generated: &BTreeSet<String>,
) -> bool {
    generated.contains(path)
        || is_test_file(path)
        || path
            .to_ascii_lowercase()
            .split('/')
            .rev()
            .skip(1)
            .any(|part| part == "__test__")
        || is_generated_file(path)
}
