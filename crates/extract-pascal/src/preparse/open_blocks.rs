//! `open_blocks`: pascal-preparse.ts:614-646.

use super::comment_or_string_end::comment_or_string_end;
use super::is_ident_start::is_ident_start;
use super::lower_slice::lower_slice;
use super::word_end::word_end;

/// The kind of block an opener starts: the fork's OPEN_BEGIN, OPEN_ASM and OPEN_OTHER (`try`, `case`, `record`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Opener {
    Begin,
    Asm,
    Other,
}

/// The blocks the code from `from` to `to` leaves open, in order, each as its opener's offset and kind, or `None` when
/// it closes a block it didn't open.
pub(crate) fn open_blocks(s: &[u16], from: usize, to: usize) -> Option<Vec<(usize, Opener)>> {
    let mut open = Vec::new();
    let mut i = from;
    while i < to {
        if let Some(k) = comment_or_string_end(s, i) {
            i = k;
            continue;
        }
        if !is_ident_start(s[i]) {
            i += 1;
            continue;
        }
        let e = word_end(s, i + 1);
        if (3..=6).contains(&(e - i)) {
            match lower_slice(s, i, e).as_str() {
                "end" => {
                    open.pop()?;
                }
                "begin" => open.push((i, Opener::Begin)),
                "asm" => open.push((i, Opener::Asm)),
                "try" | "case" | "record" => open.push((i, Opener::Other)),
                _ => {}
            }
        }
        i = e;
    }
    Some(open)
}
