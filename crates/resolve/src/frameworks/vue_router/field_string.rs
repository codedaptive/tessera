//! `field_string`: the string literal an object field's value is (fork frameworks/vue-router.ts:148,168,177).

use crate::frameworks::object_literal::is_js_space;
use crate::frameworks::read_string_at;

/// The literal starting the value text after its leading whitespace, unescaped; `None` when the value does not
/// start with a quote or a template.
pub(super) fn field_string(text: &str) -> Option<String> {
    read_string_at(text.trim_start_matches(is_js_space), 0)
}
