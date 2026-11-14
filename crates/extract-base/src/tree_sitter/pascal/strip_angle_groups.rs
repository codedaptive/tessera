//! The fork's `replace(/<[^>]*>/g, '')` on a Pascal routine's written name (tree-sitter.ts:9307, 9313).

/// `text` with every `<` up to the next `>` removed (`TList<T>.Add` is `TList.Add`). A `<` with no `>` after it
/// stays, as the regex finds no match there.
pub(crate) fn strip_angle_groups(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('<') {
        let Some(close) = rest[open..].find('>') else {
            break;
        };
        out.push_str(&rest[..open]);
        rest = &rest[open + close + 1..];
    }
    out.push_str(rest);
    out
}
