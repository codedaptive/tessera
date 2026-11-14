//! `is_space`: pascal-preparse.ts:126.

use super::chars::{CR, LF, SPACE, TAB};

/// Whether `c` is the whitespace the scan skips: space, tab, line feed or carriage return only.
pub(crate) fn is_space(c: u16) -> bool {
    c == SPACE || c == TAB || c == LF || c == CR
}
