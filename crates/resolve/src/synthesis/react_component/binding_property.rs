//! An object pattern's property, and an item's default, read as the fork's patterns read them (4fdda779
//! frameworks/react.ts:1903-1911). Those patterns use a back-reference and look-aheads, so they are read by hand.

use super::is_identifier::identifier_len;
use crate::synthesis::js_code_binds_name::{is_js_space, skip_js_space};

/// Where `\s*=(?![=>])` first matches in `text` (the start of the blanks before the first `=` that is no `==` or
/// `=>` start); `None` when no such `=` is there.
fn default_start(text: &str) -> Option<usize> {
    let b = text.as_bytes();
    let eq = (0..b.len()).find(|&e| b[e] == b'=' && !matches!(b.get(e + 1), Some(b'=' | b'>')))?;
    Some(text[..eq].trim_end_matches(is_js_space).len())
}

/// `item` without its default: the fork's `item.replace(/\s*=(?![=>])[\s\S]*$/, '')`.
pub(super) fn without_default(item: &str) -> &str {
    default_start(item).map_or(item, |start| &item[..start])
}

/// Whether `\s*(?:=(?![=>])[\s\S]*)?$` matches at `at`: only blanks are left, or a default follows them.
fn ends_property(text: &str, at: usize) -> bool {
    let p = skip_js_space(text, at);
    p == text.len()
        || (text.as_bytes()[p] == b'=' && !matches!(text.as_bytes().get(p + 1), Some(b'=' | b'>')))
}

/// `Page`, `Page = Fallback`, `default: Home`, `'default': Home`: the property's key and the pattern it binds (the
/// key itself when there is no `:`; empty when the `:` has nothing after it). `None` when `item` is no such property
/// (the fork's `^(?:([A-Za-z_$][\w$]*)|(["'])([^"']*)\2)\s*(?::\s*([\s\S]+?))?\s*(?:=(?![=>])[\s\S]*)?$`).
pub(super) fn binding_property(item: &str) -> Option<(&str, &str)> {
    let b = item.as_bytes();
    let (key, after_key) = match identifier_len(item) {
        0 => {
            let quote = *b.first().filter(|q| matches!(q, b'"' | b'\''))?;
            let close = 1 + b[1..].iter().position(|&c| c == b'"' || c == b'\'')?;
            if b[close] != quote {
                return None;
            }
            (&item[1..close], close + 1)
        }
        len => (&item[..len], len),
    };
    let colon = skip_js_space(item, after_key);
    if b.get(colon) != Some(&b':') {
        return ends_property(item, after_key).then_some((key, key));
    }
    // The lazy value: the shortest run after the `:` and its blanks that only blanks or a default follow.
    let value = skip_js_space(item, colon + 1);
    let end = (value + 1..=item.len())
        .filter(|&x| item.is_char_boundary(x))
        .find(|&x| ends_property(item, x));
    Some((key, end.map_or("", |end| &item[value..end])))
}
