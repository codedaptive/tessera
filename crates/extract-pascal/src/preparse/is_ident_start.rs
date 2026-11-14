//! `is_ident_start`: pascal-preparse.ts:120.

use super::chars::AMP;

/// Whether `c` starts an identifier: an ASCII letter, `_`, `&` (Delphi's keyword escape) or any non-ASCII unit.
pub(crate) fn is_ident_start(c: u16) -> bool {
    (65..=90).contains(&c) || (97..=122).contains(&c) || c == 95 || c == AMP || c >= 128
}
