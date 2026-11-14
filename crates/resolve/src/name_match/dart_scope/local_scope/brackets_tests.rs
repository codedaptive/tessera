//! The bracket pairs shared by the `Brackets` method tests.

use super::brackets::Brackets;

/// `a(b[c])`: `(` at 1, `[` at 3, `]` at 5, `)` at 6.
pub(super) fn pairs() -> Brackets {
    Brackets {
        at: vec![1, 3, 5, 6],
        partner: vec![Some(3), Some(2), Some(1), Some(0)],
        parent: vec![None, Some(0), Some(0), None],
    }
}
