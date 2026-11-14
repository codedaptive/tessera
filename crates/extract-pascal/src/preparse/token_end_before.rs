//! `token_end_before`: pascal-preparse.ts:189-204.

use super::chars::{LBRACE, LPAREN, RBRACE, RPAREN, STAR};
use super::is_space::is_space;
use super::last_index_of::last_index_of;
use super::unit_at::unit_at;

/// The index after the last unit before `i` that is neither whitespace nor in a `{…}` or `(*…*)` comment. A `}` or
/// `*)` with no opener before it is code. A `//` comment is not skipped: it reads backwards as code.
pub(crate) fn token_end_before(s: &[u16], mut i: usize) -> usize {
    loop {
        while i > 0 && is_space(s[i - 1]) {
            i -= 1;
        }
        let opener = if i > 0 && s[i - 1] == RBRACE {
            last_index_of(s, &[LBRACE], i.saturating_sub(2))
        } else if i > 1 && s[i - 1] == RPAREN && unit_at(s, i - 2) == STAR {
            last_index_of(s, &[LPAREN, STAR], i.saturating_sub(3))
        } else {
            return i;
        };
        match opener {
            Some(open) => i = open,
            None => return i,
        }
    }
}
