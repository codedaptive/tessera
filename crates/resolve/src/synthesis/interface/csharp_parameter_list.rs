//! `csharp_parameter_list`: a C# method's parameter list, read from its declaration (4fdda779,
//! override-parameters.ts:189-252).

use super::closing_bracket::closing_bracket;
use ::resolve_base::context::{file_lines, ResolutionContext};
use ::shared::Node;

/// How far a declaration is read for its parameter list: attributes, then a parameter a line.
const CSHARP_HEAD_LINES: usize = 40;

/// The text of `method`'s parameter list without its parentheses, read from its declaration: past its attribute
/// sections (`[Obsolete("Put(int) instead")]`), the `( … )` after its name, type parameters allowed between
/// (`Save<T>(…)`), with comments and string literals blanked. An explicit interface implementation, `object
/// IStore.Put(string key)`, is found by its name `Put` like any other. `None` when the file or the list can't be read.
pub(super) fn csharp_parameter_list(method: &Node, ctx: &dyn ResolutionContext) -> Option<String> {
    let lines = file_lines(ctx, &method.file_path)?;
    let start = method.start_line as usize;
    if start < 1 || start > lines.len() {
        return None;
    }
    let end = lines
        .len()
        .min((method.end_line as usize).max(start))
        .min(start - 1 + CSHARP_HEAD_LINES);
    let first = &lines[start - 1];
    let first = first.get(method.start_column as usize..).unwrap_or(first);
    let rest = lines.get(start..end).unwrap_or(&[]);
    let head = blank_csharp_trivia(
        &std::iter::once(first)
            .chain(rest.iter().map(String::as_str))
            .collect::<Vec<_>>()
            .join("\n"),
    );
    let bytes = head.as_bytes();
    let mut at = 0;
    loop {
        while bytes.get(at).is_some_and(u8::is_ascii_whitespace) {
            at += 1;
        }
        if bytes.get(at) != Some(&b'[') {
            break;
        }
        at = closing_bracket(bytes, at)? + 1;
    }
    let open = list_open(bytes, at, method.name.as_bytes())?;
    let close = closing_bracket(bytes, open)?;
    Some(head[open + 1..close].to_string())
}

fn is_word(c: u8) -> bool {
    c.is_ascii_alphanumeric() || c == b'_'
}

/// The `(` of the first `name`, `@name`, `name<…>` or `name (` from `from` that no word or `@` runs into (the fork's
/// `(?<![\w@])@?name\s*(?:<[^<>()]*>)?\s*\(`).
fn list_open(head: &[u8], from: usize, name: &[u8]) -> Option<usize> {
    if name.is_empty() {
        return None;
    }
    let mut i = from;
    while i + name.len() <= head.len() {
        if &head[i..i + name.len()] == name && starts_clear(head, i) {
            if let Some(open) = paren_after(head, i + name.len()) {
                return Some(open);
            }
        }
        i += 1;
    }
    None
}

/// No word or `@` runs into the name at `at`, counting one `@` before it as the name's own.
fn starts_clear(head: &[u8], at: usize) -> bool {
    let clear = |i: Option<usize>| i.is_none_or(|i| !is_word(head[i]) && head[i] != b'@');
    match at.checked_sub(1) {
        Some(p) if head[p] == b'@' => clear(p.checked_sub(1)),
        p => clear(p),
    }
}

/// The `(` after whitespace, an optional `<…>` holding no brackets of either kind, and whitespace from `at`.
fn paren_after(head: &[u8], mut at: usize) -> Option<usize> {
    let skip = |mut i: usize| {
        while head.get(i).is_some_and(u8::is_ascii_whitespace) {
            i += 1;
        }
        i
    };
    at = skip(at);
    if head.get(at) == Some(&b'<') {
        let close = at
            + 1
            + head[at + 1..]
                .iter()
                .position(|c| matches!(c, b'<' | b'>' | b'(' | b')'))?;
        if head[close] != b'>' {
            return None;
        }
        at = skip(close + 1);
    }
    (head.get(at) == Some(&b'(')).then_some(at)
}

/// C# source with its comments and the contents of its string and character literals blanked, newlines kept.
/// `@"…"` and `$@"…"` escape a quote by doubling it; the others by a backslash, and end at a line's end.
fn blank_csharp_trivia(text: &str) -> String {
    let t = text.as_bytes();
    let mut out = Vec::with_capacity(t.len());
    let blank = |out: &mut Vec<u8>, part: &[u8]| {
        out.extend(part.iter().map(|&c| if c == b'\n' { c } else { b' ' }));
    };
    let mut i = 0;
    while i < t.len() {
        let c = t[i];
        let next = t.get(i + 1).copied();
        if c == b'/' && matches!(next, Some(b'/' | b'*')) {
            let stop = if next == Some(b'/') {
                t[i..]
                    .iter()
                    .position(|&b| b == b'\n')
                    .map_or(t.len(), |p| i + p)
            } else {
                t[i + 2..]
                    .windows(2)
                    .position(|w| w == b"*/")
                    .map_or(t.len(), |p| i + 2 + p + 2)
            };
            blank(&mut out, &t[i..stop]);
            i = stop;
            continue;
        }
        if c == b'"' || c == b'\'' {
            let before = |k: usize| i.checked_sub(k).map(|p| t[p]);
            let verbatim = c == b'"'
                && (before(1) == Some(b'@')
                    || (before(2) == Some(b'@') && before(1) == Some(b'$')));
            let mut j = i + 1;
            while j < t.len() {
                let escaped = if verbatim {
                    t[j] == b'"' && t.get(j + 1) == Some(&b'"')
                } else {
                    t[j] == b'\\'
                };
                if escaped {
                    j += 2;
                    continue;
                }
                if t[j] == c || (!verbatim && t[j] == b'\n') {
                    break;
                }
                j += 1;
            }
            out.push(c);
            blank(&mut out, &t[i + 1..j.min(t.len())]);
            out.extend(t.get(j));
            i = j + 1;
            continue;
        }
        out.push(c);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}
