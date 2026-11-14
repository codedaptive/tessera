//! Whether a char can start an identifier (4fdda779 jsx-code.ts:60-61).

use super::is_space::is_space;
use super::none::NONE;

/// `NONE` is excluded by hand: the fork's `NaN > 127` is false.
pub(super) fn is_id_start(c: u32) -> bool {
    (97..=122).contains(&c)
        || (65..=90).contains(&c)
        || c == 36
        || c == 95
        || (c > 127 && c != NONE && !is_space(c))
}
