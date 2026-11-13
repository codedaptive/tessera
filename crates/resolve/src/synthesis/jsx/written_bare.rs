//! `written_bare`: whether code writes a name outside a tag (4fdda779 callback-synthesizer.ts:2262-2274).

use super::code_scan::{byte_at, is_id_char, pos};
use super::destructures::occurrences;

/// Whether `src` writes `name` other than in a tag (`<Name`, `</Name`): a parent binds a name only where it
/// writes it bare (`const Content =`, `(Widget) =>`), so the check for that runs only on these.
pub(super) fn written_bare(src: &str, name: &str) -> bool {
    occurrences(src, name, 0, src.len()).any(|at| {
        let at = pos(at);
        let before = byte_at(src, at - 1);
        let whole = !is_id_char(before) && !is_id_char(byte_at(src, at + pos(name.len())));
        let in_tag = before == Some(b'<') || (before == Some(b'/') && byte_at(src, at - 2) == Some(b'<'));
        whole && !in_tag
    })
}
