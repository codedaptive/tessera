//! `unclosed_angle`: the `<` a position sits inside, in a flat token list.

use super::RustToken;

/// The index of the last `<` or `<<` in `before` that no later `>` or `>>` closes. Any `<` counts, generic or
/// comparison; callers decide what it opens.
pub(crate) fn unclosed_angle(source: &str, before: &[RustToken]) -> Option<usize> {
    let mut closes = 0usize;
    for index in (0..before.len()).rev() {
        match &source[before[index].start..before[index].end] {
            ">" => closes += 1,
            ">>" => closes += 2,
            "<" | "<<" if closes == 0 => return Some(index),
            "<" => closes -= 1,
            "<<" => closes = closes.saturating_sub(2),
            _ => {}
        }
    }
    None
}
