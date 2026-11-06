//! `rust_value_effects`: read trailing await and Option/Result extraction steps before typing a value.

use super::rust_trailing_call;

pub(crate) fn rust_value_effects(value: &str) -> (&str, usize, usize) {
    let mut v = value.trim();
    let mut unwraps = 0;
    let mut awaits = 0;
    loop {
        let before = v;
        if let Some(rest) = v.strip_suffix(".await") {
            v = rest.trim_end();
            awaits += 1;
        }
        if let Some(rest) = v.strip_suffix('?') {
            v = rest.trim_end();
            unwraps += 1;
        }
        if let Some((callee, _)) = rust_trailing_call(v) {
            if let Some(rest) = callee
                .strip_suffix(".unwrap")
                .or_else(|| callee.strip_suffix(".expect"))
            {
                v = rest.trim_end();
                unwraps += 1;
            }
        }
        if before == v {
            break;
        }
    }
    (v, unwraps, awaits)
}
