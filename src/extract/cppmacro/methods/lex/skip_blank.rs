//! `skip_blank`: the macro-method pass's `skipBlank`.

use crate::extract::js::is_js_space;

/// Past the JavaScript whitespace (`\s`, the non-ASCII spaces too) at `at` in `view`.
pub(crate) fn skip_blank(view: &[u8], at: usize) -> usize {
    at + view.get(at..).map_or(0, |rest| rest.iter().take_while(|&&b| is_js_space(b)).count())
}
