//! `ts_field_on_line`: the first declaration of a field one TS/JS class-body line holds.

use super::ts_field_read::TsFieldRead;
use regex::Regex;
use std::sync::LazyLock;

/// What a pattern's match declares: the type in this capture group, or a declaration the port does not read.
#[derive(Clone, Copy)]
enum Reads {
    Type(usize),
    Unhandled,
}

// Fork `TS_FIELD_PATTERNS_AT`, `name-matcher.ts:30129-30141`, in order: the field spelled `[\w$#]+` and tried
// anchored at a whole-token occurrence of it, where it consumes exactly the field (every pattern needs `\s`, `?`,
// `!`, `:` or `=` next). JavaScript's ASCII `\w` is written out and its `\b` is `(?-u:\b)` (Rust's are Unicode); the
// regex crate has no lookbehind or sticky flag, so `ts_field_on_line` finds the positions itself and each pattern
// is anchored with `^` on the rest of the line. A compile error reads no declaration.
static PATTERNS: LazyLock<Result<Vec<(Regex, Reads)>, regex::Error>> = LazyLock::new(|| {
    const FIELD: &str = r"^[0-9A-Za-z_$#]+(?-u:\b)";
    [
        (r"\s*[?!]?\s*:\s*(?:readonly\s+)?typeof\s+[A-Za-z_$][0-9A-Za-z_.$]*", Reads::Unhandled),
        (r"\s*[?!]?\s*:\s*(?:readonly\s+)?([A-Za-z_$][0-9A-Za-z_.$]*)", Reads::Type(1)),
        (r"\s*=\s*new\s+([A-Za-z_$][0-9A-Za-z_.$]*)", Reads::Type(1)),
        (
            r"\s*=\s*this\.(?:([0-9A-Za-z_$#]+)\.)?([0-9A-Za-z_$#]+)\(\s*(?:new\s+|((?:this\.)?(?:[0-9A-Za-z_$#]+\.)*createInstance)\s*\(\s*)([A-Za-z_$][0-9A-Za-z_.$]*)",
            Reads::Unhandled,
        ),
        (
            r"\s*=\s*(inject|(?:this\.)?(?:[0-9A-Za-z_$#]+\.)*createInstance)\s*(?:<\s*([A-Z][0-9A-Za-z_.$]*)[^;=(){}]*>)?\s*\(\s*([A-Z][0-9A-Za-z_.$]*)",
            Reads::Unhandled,
        ),
    ]
    .into_iter()
    .map(|(rest, reads)| Regex::new(&format!("{FIELD}{rest}")).map(|re| (re, reads)))
    .collect()
});

/// A character of a TS/JS field token (fork `TS_TOKEN_CHAR`, `name-matcher.ts:30127`).
fn is_token_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || matches!(c, '_' | '$' | '#')
}

/// The byte offsets where `field` stands on `line` as a whole token: no token character right before or right after
/// it (fork `name-matcher.ts:30223-30227`).
fn token_positions(line: &str, field: &str) -> Vec<usize> {
    line.char_indices()
        .map(|(i, _)| i)
        .filter(|&i| line[i..].starts_with(field))
        .filter(|&i| !line[..i].chars().next_back().is_some_and(is_token_char))
        .filter(|&i| !line[i + field.len()..].chars().next().is_some_and(is_token_char))
        .collect()
}

/// The first declaration of `field` on `line`, each pattern in order tried at every whole-token position of the
/// field before the next pattern (fork `tsFieldOnLine`, `name-matcher.ts:30221-30238`, reading the match as
/// `tsFieldMatch` :30145-30165 does): a typed field `next: Service` (also `?:`, `!:`, `readonly`) or a construction
/// `child = new Service()` gives its type; a `typeof` value type, a wrapper or an injector is `Unhandled`. None when
/// no pattern matches.
pub(crate) fn ts_field_on_line(line: &str, field: &str) -> Option<TsFieldRead> {
    let at = token_positions(line, field);
    PATTERNS.as_ref().ok()?.iter().find_map(|(re, reads)| {
        at.iter().find_map(|&i| {
            let found = re.captures(&line[i..])?;
            Some(match *reads {
                Reads::Type(group) => TsFieldRead::Type(found.get(group)?.as_str().to_owned()),
                Reads::Unhandled => TsFieldRead::Unhandled,
            })
        })
    })
}
