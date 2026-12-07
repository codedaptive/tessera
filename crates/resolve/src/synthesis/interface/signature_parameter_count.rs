//! `signature_parameter_count`: how many parameters a Java, Kotlin or Scala method declares, read from its stored
//! signature (4fdda779, override-parameters.ts:158-187, :255-276, :319-338, :377-390).

use super::closing_bracket::closing_bracket;
use super::closing_quote::closing_quote;
use super::split_parameters::split_parameters;
use super::top_level_index::top_level_index;
use ::shared::{Language, Node};

/// How many parameters `method` declares, read from its stored signature: `Object (String key)` in Java, the list
/// last; `(key: String): Any?` in Kotlin and `(id: Long): Any` in Scala, the list first, where a Scala `: Int` takes
/// none. A Java receiver (`Foo this`) is no parameter. `None` for another language, or when the list or one of its
/// parameters can't be read.
pub(super) fn signature_parameter_count(method: &Node) -> Option<usize> {
    let sig = method.signature.as_deref()?.trim();
    if sig.is_empty() {
        return None;
    }
    let groups = paren_groups(sig.as_bytes());
    let list = match method.language {
        Language::Java => {
            let &(open, close) = groups.last()?;
            (close == sig.len() - 1).then(|| &sig[open + 1..close])?
        }
        Language::Scala if sig.starts_with(':') => "",
        Language::Kotlin | Language::Scala => {
            let &(open, close) = groups.first()?;
            (open == 0).then(|| &sig[1..close])?
        }
        _ => return None,
    };
    let mut count = 0;
    for param in split_parameters(list) {
        let bare = strip_annotations(param);
        let receiver = match method.language {
            Language::Java => java_receiver(&bare)?,
            _ => declares_type(bare.trim()).then_some(false)?,
        };
        count += usize::from(!receiver);
    }
    Some(count)
}

/// Whether a Java parameter, a type and then a name (`final List<String> lines`, `String... parts`, a C-style
/// `int data[]`), is the receiver (`Foo this`); `None` when it has no type before its name.
fn java_receiver(param: &str) -> Option<bool> {
    let p = without_final(param);
    let p = p.trim();
    let mut end = p.len();
    while let Some(open) = p[..end]
        .trim_end()
        .strip_suffix(']')
        .and_then(|t| t.trim_end().strip_suffix('['))
    {
        end = open.trim_end().len();
    }
    let b = p.as_bytes();
    let run = b[..end]
        .iter()
        .rev()
        .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$'))
        .count();
    let start =
        (end - run..end).find(|&i| b[i].is_ascii_alphabetic() || matches!(b[i], b'_' | b'$'))?;
    (!p[..start].trim().is_empty()).then(|| &p[start..end] == "this")
}

/// `text` with each word `final` a space.
fn without_final(text: &str) -> String {
    let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    for (at, keyword) in text.match_indices("final") {
        let end = at + keyword.len();
        if (at > 0 && word(b[at - 1])) || b.get(end).is_some_and(|&c| word(c)) {
            continue;
        }
        out.push_str(&text[from..at]);
        out.push(' ');
        from = end;
    }
    out.push_str(&text[from..]);
    out
}

/// Whether a Kotlin or Scala parameter (`vararg keys: String`, `count: Double = 1.0`, `f: => Unit`) declares a type:
/// text after its top-level `:` and before its default value.
fn declares_type(param: &str) -> bool {
    let Some(colon) = top_level_index(param.as_bytes(), |i| param.as_bytes()[i] == b':') else {
        return false;
    };
    let ty = &param[colon + 1..];
    let b = ty.as_bytes();
    let assign = top_level_index(b, |i| b[i] == b'=' && b.get(i + 1) != Some(&b'>'));
    !assign.map_or(ty, |a| &ty[..a]).trim().is_empty()
}

/// `text` with each annotation (`@Named("id")`, `@param:JsonProperty("x")`, `@a.b.C`) and its arguments a space.
fn strip_annotations(text: &str) -> String {
    let b = text.as_bytes();
    let mut out = String::with_capacity(text.len());
    let mut from = 0;
    let mut i = 0;
    while i < b.len() {
        let Some(name_end) = (b[i] == b'@').then(|| annotation_name_end(b, i)).flatten() else {
            i += 1;
            continue;
        };
        let open = skip_whitespace(b, name_end);
        let next = if b.get(open) == Some(&b'(') {
            closing_bracket(b, open).map_or(b.len(), |close| close + 1)
        } else {
            name_end
        };
        out.push_str(&text[from..i]);
        out.push(' ');
        from = next;
        i = next;
    }
    out.push_str(&text[from..]);
    out
}

/// Where the annotation name after the `@` at `at` ends: a name, then perhaps a `:` use-site target's name, then
/// `.`-separated names; `None` when no name follows.
fn annotation_name_end(b: &[u8], at: usize) -> Option<usize> {
    let name = |i: usize| {
        b.get(i)
            .filter(|c| c.is_ascii_alphabetic() || matches!(c, b'_' | b'$'))?;
        Some(
            i + b[i..]
                .iter()
                .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'$'))
                .count(),
        )
    };
    let after = |end: usize, sep: u8| {
        let at = skip_whitespace(b, end);
        (b.get(at) == Some(&sep))
            .then(|| name(skip_whitespace(b, at + 1)))
            .flatten()
    };
    let mut end = name(skip_whitespace(b, at + 1))?;
    if let Some(target) = after(end, b':') {
        end = target;
    }
    while let Some(next) = after(end, b'.') {
        end = next;
    }
    Some(end)
}

fn skip_whitespace(b: &[u8], mut i: usize) -> usize {
    while b.get(i).is_some_and(u8::is_ascii_whitespace) {
        i += 1;
    }
    i
}

/// The top-level `( … )` groups of `text`, as (open, close) index pairs, string literals skipped; the groups before
/// one left open.
fn paren_groups(text: &[u8]) -> Vec<(usize, usize)> {
    let mut groups = Vec::new();
    let mut i = 0;
    while i < text.len() {
        match text[i] {
            b'"' | b'\'' => i = closing_quote(text, i),
            b'(' => {
                let Some(close) = closing_bracket(text, i) else {
                    return groups;
                };
                groups.push((i, close));
                i = close;
            }
            _ => {}
        }
        i += 1;
    }
    groups
}
