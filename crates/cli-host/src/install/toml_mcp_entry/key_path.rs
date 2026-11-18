//! `key_path`: the dotted key at the start of a TOML table header or key line.

/// The keys of the dotted key at the start of `text` and the text after it, whitespace around keys and dots
/// skipped. A key is bare (`A-Za-z0-9_-`), a basic string (`"..."`) or a literal string (`'...'`). In a basic
/// string `\"` and `\\` are read as `"` and `\`; any other escape is kept as written, so it never equals a bare key.
/// None when `text` does not start with a key.
pub(crate) fn key_path(text: &str) -> Option<(Vec<String>, &str)> {
    let mut keys = Vec::new();
    let mut rest = text;
    loop {
        let (key, after) = key(rest.trim_start())?;
        keys.push(key);
        rest = after.trim_start();
        match rest.strip_prefix('.') {
            Some(next) => rest = next,
            None => return Some((keys, rest)),
        }
    }
}

fn key(text: &str) -> Option<(String, &str)> {
    if let Some(body) = text.strip_prefix('"') {
        return basic_string(body);
    }
    if let Some(body) = text.strip_prefix('\'') {
        let end = body.find('\'')?;
        return Some((body[..end].to_owned(), &body[end + 1..]));
    }
    let end = text.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-')).unwrap_or(text.len());
    (end > 0).then(|| (text[..end].to_owned(), &text[end..]))
}

fn basic_string(body: &str) -> Option<(String, &str)> {
    let mut key = String::new();
    let mut chars = body.char_indices();
    while let Some((at, c)) = chars.next() {
        match c {
            '"' => return Some((key, &body[at + 1..])),
            '\\' => match chars.next()?.1 {
                escaped @ ('"' | '\\') => key.push(escaped),
                other => {
                    key.push('\\');
                    key.push(other);
                }
            },
            c => key.push(c),
        }
    }
    None
}
