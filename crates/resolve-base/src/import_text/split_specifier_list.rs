//! `split_specifier_list`: split a comment-free specifier list on its commas.

/// Splits on the commas between specifiers, not those inside a string name (`"a,b" as c`).
pub(super) fn split_specifier_list(list: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut start, mut quote) = (0, None);
    let mut chars = list.char_indices();
    while let Some((i, ch)) = chars.next() {
        match quote {
            Some(_) if ch == '\\' => {
                chars.next();
            }
            Some(q) if ch == q => quote = None,
            Some(_) => {}
            None if ch == '"' || ch == '\'' => quote = Some(ch),
            None if ch == ',' => {
                out.push(&list[start..i]);
                start = i + 1;
            }
            None => {}
        }
    }
    out.push(&list[start..]);
    out
}
