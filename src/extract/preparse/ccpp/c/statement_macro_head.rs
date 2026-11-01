//! `statement_macro_head`: the head regex of the fork's `blankCStatementMacroCalls`.

const KEYWORDS: &[&[u8]] = &[b"if", b"while", b"for", b"switch", b"return", b"do", b"else", b"sizeof"];

/// `^[ \t]+([a-z_][a-z0-9_]*|[A-Z_][A-Z0-9_]*)[ \t]*\(` on a line, the name no control keyword: the name's start
/// and the `(`. A PascalCase name matches neither alternative (a constructor, if the file is C++).
pub(crate) fn statement_macro_head(line: &[u8]) -> Option<(usize, usize)> {
    let indent = line.iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    if indent == 0 {
        return None;
    }
    fn lower(b: u8) -> bool {
        b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'
    }
    fn upper(b: u8) -> bool {
        b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_'
    }
    let first = *line.get(indent)?;
    let tries: [(bool, fn(u8) -> bool); 2] =
        [(first.is_ascii_lowercase() || first == b'_', lower), (first.is_ascii_uppercase() || first == b'_', upper)];
    // The fork tests the keyword after the regex matched, so a keyword stops the line (no second alternative).
    let (_, class) = tries.into_iter().find(|t| t.0 && {
        let end = indent + 1 + line[indent + 1..].iter().take_while(|&&b| (t.1)(b)).count();
        let open = end + line[end..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
        line.get(open) == Some(&b'(')
    })?;
    let end = indent + 1 + line[indent + 1..].iter().take_while(|&&b| class(b)).count();
    let open = end + line[end..].iter().take_while(|&&b| b == b' ' || b == b'\t').count();
    (!KEYWORDS.contains(&&line[indent..end])).then_some((indent, open))
}
