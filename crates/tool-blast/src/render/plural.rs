//! `plural`: a count with its noun.

/// The fork's `plural` (render.ts:43): `n` and `one`, with an `s` added unless `n` is 1.
pub(crate) fn plural(n: usize, one: &str) -> String {
    if n == 1 {
        format!("{n} {one}")
    } else {
        format!("{n} {one}s")
    }
}
