//! `unclosed_angle`: the `<` a position sits inside, in a flat token list.

use super::RustToken;

/// The index of the last `<` or `<<` in `before` that later `>` and `>>` tokens do not fully close, including a
/// `<<` whose second half alone a later `>` closes (`Mask<<u8 as Bits>::Repr`). Any `<` counts, generic or
/// comparison; callers decide what it opens.
pub(crate) fn unclosed_angle(source: &str, before: &[RustToken]) -> Option<usize> {
    let mut closes = 0usize;
    for index in (0..before.len()).rev() {
        match &source[before[index].start..before[index].end] {
            ">" => closes += 1,
            ">>" => closes += 2,
            "<" if closes == 0 => return Some(index),
            "<<" if closes < 2 => return Some(index),
            "<" => closes -= 1,
            "<<" => closes -= 2,
            _ => {}
        }
    }
    None
}
