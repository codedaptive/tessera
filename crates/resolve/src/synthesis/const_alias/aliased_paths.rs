//! `aliased_paths`: the dotted names an initializer hands on (4fdda779 const-alias-synthesizer.ts:151-154, with
//! `readTopLevel` :82-127 and `pathsIn` :129-143).
//!
//! Offsets are bytes where the fork counts UTF-16 units; every delimiter read is ASCII, so each slice stays on a char
//! boundary and the answers are the fork's. The fork's `\s` (in `trim`, `CAST_AT`, `NAME_PATH` and the `[\s?]` it
//! removes) is JavaScript's, read here with `is_js_space`; its `\w` and `\d` are ASCII, written as ASCII classes.

use std::sync::LazyLock;

use regex::Regex;

use crate::frameworks::object_literal::{match_bracket, skip_js_space, skip_string};
use crate::is_js_space::is_js_space;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};

/// Words shaped like a name that bind nothing a value could hand on (fork :47).
const NOT_A_BINDING: [&str; 8] = ["true", "false", "null", "undefined", "this", "super", "NaN", "Infinity"];

/// How far a conditional may nest in its own arms before it is no alias a person wrote (fork :56).
const MAX_NESTING: usize = 8;

/// The fork's `NAME_PATH` (:49); `[[\s\x{FEFF}]&&[^\x{85}]]` is JavaScript's `\s`, as `is_js_space` reads it.
static NAME_PATH: LazyLock<Result<Regex, regex::Error>> = LazyLock::new(|| {
    Regex::new(
        r"^[A-Za-z_$][A-Za-z0-9_$]*(?:[[\s\x{FEFF}]&&[^\x{85}]]*\??\.[[\s\x{FEFF}]&&[^\x{85}]]*[A-Za-z_$][A-Za-z0-9_$]*)*$",
    )
});

/// What an initializer does at its own top level (the fork's `TopLevel`, :70-75).
enum TopLevel<'a> {
    /// The arms of a conditional, or the operands of a `??` / `||` chain.
    Operands(Vec<&'a str>),
    /// Where an `as` or `satisfies` cast starts.
    Cast(usize),
    /// Neither.
    Plain,
}

/// The fork's sticky `CAST_AT` (`/\s+(?:as|satisfies)\s/y`, :50) tested at `i`: whitespace, the word, whitespace.
fn cast_at(code: &str, i: usize) -> bool {
    let word = skip_js_space(code, i);
    word > i
        && ["as", "satisfies"].iter().any(|w| {
            code[word..]
                .strip_prefix(w)
                .and_then(|rest| rest.chars().next())
                .is_some_and(is_js_space)
        })
}

/// The fork's `MOCK_TYPE` (`/\bMock/`, :53): `Mock` with no ASCII word character before it.
fn names_a_mock(text: &str) -> bool {
    text.match_indices("Mock").any(|(at, _)| {
        !text.as_bytes()[..at]
            .last()
            .is_some_and(|b| b.is_ascii_alphanumeric() || *b == b'_')
    })
}

/// A `??` or `||` at `i` outside a conditional closes the operand before it (fork :99-104, :111-116).
fn split_operand<'a>(code: &'a str, i: usize, question: Option<usize>, operands: &mut Vec<&'a str>, start: &mut usize) {
    if question.is_none() {
        operands.push(&code[*start..i]);
        *start = i + 2;
    }
}

/// The conditional `read_top_level` is inside: where its `?` is, and how many conditionals its arms open.
#[derive(Default)]
struct Conditional {
    question: Option<usize>,
    nested: usize,
}

/// A `?` or `:` at `i` that is not part of a `??` (fork :105-110): a `?` opens the conditional or one nested in its
/// arms, a `:` closes a nested one, and the outer conditional's `:` gives its two arms. `?.` is optional chaining
/// unless a digit follows (`a?.5:b` is a conditional), fork :105.
fn conditional_step<'a>(code: &'a str, i: usize, cond: &mut Conditional) -> Option<TopLevel<'a>> {
    let b = code.as_bytes();
    let chains = b.get(i + 1) == Some(&b'.') && !b.get(i + 2).is_some_and(u8::is_ascii_digit);
    match (b[i], cond.question) {
        (b'?', _) if chains => {}
        (b'?', None) => cond.question = Some(i),
        (b'?', Some(_)) => cond.nested += 1,
        (b':', Some(q)) if cond.nested == 0 => return Some(TopLevel::Operands(vec![&code[q + 1..i], &code[i + 1..]])),
        (b':', Some(_)) => cond.nested -= 1,
        _ => {}
    }
    None
}

/// `code` read past its strings and brackets (fork :82-127). `None` when it can't be read that way, or is an arrow
/// function. The loop steps past a skipped string or bracket the way the fork's `i++` does.
fn read_top_level(code: &str) -> Option<TopLevel<'_>> {
    let b = code.as_bytes();
    let mut operands = Vec::new();
    let mut cond = Conditional::default();
    let mut start = 0;
    let mut cast = None;
    let mut i = 0;
    while i < b.len() && cast.is_none() {
        let next = b.get(i + 1).copied();
        match (b[i], cond.question) {
            (b'"' | b'\'' | b'`', _) => i = skip_string(code, i)?,
            (b'(' | b'[' | b'{', _) => i = match_bracket(code, i)?,
            (b')' | b']' | b'}', _) => return None,
            (b'?' | b'|', question) if next == Some(b[i]) => {
                split_operand(code, i, question, &mut operands, &mut start);
                i += 1;
            }
            (b'?' | b':', _) => {
                if let Some(arms) = conditional_step(code, i, &mut cond) {
                    return Some(arms);
                }
            }
            (b'=', None) if next == Some(b'>') && operands.is_empty() => return None,
            (_, None) if cast_at(code, i) => cast = Some(i),
            _ => {}
        }
        i += 1;
    }
    if cond.question.is_some() {
        return None;
    }
    if operands.is_empty() {
        return Some(cast.map_or(TopLevel::Plain, TopLevel::Cast));
    }
    operands.push(&code[start..]);
    Some(TopLevel::Operands(operands))
}

/// The fork's `pathsIn` (:129-143).
fn paths_in(code: &str, nesting: usize) -> Vec<String> {
    let text = code.trim_matches(is_js_space);
    if text.is_empty() || nesting > MAX_NESTING {
        return Vec::new();
    }
    match read_top_level(text) {
        None => Vec::new(),
        Some(TopLevel::Operands(operands)) => operands.iter().flat_map(|op| paths_in(op, nesting + 1)).collect(),
        Some(TopLevel::Cast(at)) if names_a_mock(&text[at..]) => Vec::new(),
        Some(TopLevel::Cast(at)) => paths_in(&text[..at], nesting + 1),
        Some(TopLevel::Plain) => plain_path(text, nesting),
    }
}

/// `pathsIn` past its operands and casts (fork :136-142): a trailing `!`, a whole paren, or the dotted name itself.
fn plain_path(text: &str, nesting: usize) -> Vec<String> {
    if let Some(inner) = text.strip_suffix('!') {
        return paths_in(inner, nesting + 1);
    }
    if text.starts_with('(') {
        return if match_bracket(text, 0) == Some(text.len() - 1) {
            paths_in(&text[1..text.len() - 1], nesting + 1)
        } else {
            Vec::new()
        };
    }
    if !NAME_PATH.as_ref().is_ok_and(|re| re.is_match(text)) {
        return Vec::new();
    }
    let path: String = text.chars().filter(|&c| c != '?' && !is_js_space(c)).collect();
    let root = path.split('.').next().unwrap_or_default();
    if NOT_A_BINDING.contains(&root) {
        Vec::new()
    } else {
        vec![path]
    }
}

/// The names an initializer hands on, dotted, each once in first-seen order: `a.b` for `a.b`, `a?.b`, `(a.b)` and
/// `a.b as F`, both arms of a conditional, every operand of `??` and `||`. A call, a `bind`, `new`, a literal, an
/// `&&` or a cast to a mock hands on no name it writes, and an arm that is one of those is left out (fork :145-154).
pub(crate) fn aliased_paths(initializer: &str) -> Vec<String> {
    let code = if initializer.contains("//") || initializer.contains("/*") {
        strip_comments_for_regex(initializer, CommentLang::TypeScript)
    } else {
        initializer.to_owned()
    };
    let mut seen = Vec::new();
    for path in paths_in(&code, 0) {
        if !seen.contains(&path) {
            seen.push(path);
        }
    }
    seen
}
