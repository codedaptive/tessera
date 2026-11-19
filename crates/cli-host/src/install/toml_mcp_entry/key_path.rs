//! `key_path`: the dotted key at the start of a TOML table header or key line.

/// The keys of the dotted key at the start of `text` and the text after it, whitespace around keys and dots
/// skipped. A key is bare (`A-Za-z0-9_-`), a basic string (`"..."`) or a literal string (`'...'`). A basic
/// string's escapes are decoded as TOML 1.0 defines them: `\b \t \n \f \r \" \\`, `\uXXXX` and `\UXXXXXXXX` (a
/// Unicode scalar value). None when `text` does not start with a key, or a basic string holds any other escape.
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
            '\\' => key.push(escape(&mut chars)?),
            c => key.push(c),
        }
    }
    None
}

/// The character an escape stands for, its backslash already read; `chars` is left after the escape.
fn escape(chars: &mut std::str::CharIndices) -> Option<char> {
    let width = match chars.next()?.1 {
        'b' => return Some('\u{8}'),
        't' => return Some('\t'),
        'n' => return Some('\n'),
        'f' => return Some('\u{c}'),
        'r' => return Some('\r'),
        c @ ('"' | '\\') => return Some(c),
        'u' => 4,
        'U' => 8,
        _ => return None,
    };
    let hex: String = chars.by_ref().take(width).map(|(_, c)| c).collect();
    if hex.len() != width || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    char::from_u32(u32::from_str_radix(&hex, 16).ok()?)
}
