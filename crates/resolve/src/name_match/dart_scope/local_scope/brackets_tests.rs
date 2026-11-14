//! `Brackets` answers where an offset sits among the pairs.

use super::brackets::Brackets;

/// `a(b[c])`: `(` at 1, `[` at 3, `]` at 5, `)` at 6.
fn pairs() -> Brackets {
    Brackets {
        at: vec![1, 3, 5, 6],
        partner: vec![Some(3), Some(2), Some(1), Some(0)],
        parent: vec![None, Some(0), Some(0), None],
    }
}

// Fork dart-local-scope.ts:508-518: the first bracket at or after an offset.
#[test]
fn zut_first_from_finds_the_next_bracket() {
    let b = pairs();
    assert_eq!(b.first_from(0), 0);
    assert_eq!(b.first_from(3), 1);
    assert_eq!(b.first_from(4), 2);
    assert_eq!(b.first_from(7), 4);
}

// Fork dart-local-scope.ts:520-524: a bracket exactly at the offset, or none.
#[test]
fn zut_index_at_needs_a_bracket_there() {
    let b = pairs();
    assert_eq!(b.index_at(3), Some(1));
    assert_eq!(b.index_at(4), None);
}

// Fork dart-local-scope.ts:526-532: an open bracket before the offset, or the one around a closed pair.
#[test]
fn zut_innermost_open_bracket_around_an_offset() {
    let code = b"a(b[c])";
    let b = pairs();
    assert_eq!(b.innermost(code, 4), Some(1));
    assert_eq!(b.innermost(code, 6), Some(0));
    assert_eq!(b.innermost(code, 0), None);
    assert_eq!(b.innermost(code, 7), None);
}
