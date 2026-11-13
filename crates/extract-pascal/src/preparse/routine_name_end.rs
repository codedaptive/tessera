//! `routine_name_end`: pascal-preparse.ts:273-300.

use super::chars::{DOT, GT, LF, LPAREN, LT, RPAREN, SEMI};
use super::is_ident_start::is_ident_start;
use super::skip_trivia::skip_trivia;
use super::unit_at::unit_at;
use super::word_end::word_end;

/// The index after a routine's name (`Name`, `TFoo.Bar`, `TFoo<T>.Bar<U>`, `Get<T: class, constructor>`) read from
/// `i`, or `i` itself with trivia skipped when no name starts there (`procedure(…) of object`). A `<` whose list meets
/// a `;`, a parenthesis or a line feed before it closes is no generic parameter list, and the name ends before it.
pub(crate) fn routine_name_end(s: &[u16], mut i: usize) -> usize {
    loop {
        i = skip_trivia(s, i);
        if !is_ident_start(unit_at(s, i)) {
            return i;
        }
        i = word_end(s, i + 1);
        let mut j = skip_trivia(s, i);
        if unit_at(s, j) == LT {
            let mut depth = 0i32;
            while j < s.len() {
                match s[j] {
                    LT => depth += 1,
                    GT => {
                        depth -= 1;
                        if depth == 0 {
                            j += 1;
                            break;
                        }
                    }
                    SEMI | LPAREN | RPAREN | LF => return i,
                    _ => {}
                }
                j += 1;
            }
            i = j;
            j = skip_trivia(s, i);
        }
        if unit_at(s, j) != DOT {
            return i;
        }
        i = j + 1;
    }
}
