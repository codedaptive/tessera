//! `csharp_parameter_types`: the parameter types a C# method declares, as overrides compare them (4fdda779,
//! override-parameters.ts:157-169, :278-316, :340-351).

use super::closing_bracket::closing_bracket;
use super::csharp_parameter_list::csharp_parameter_list;
use super::top_level_index::top_level_index;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

/// C#'s keyword for each BCL type it aliases: `String key` and `string key` are one parameter type.
const CSHARP_KEYWORD_TYPES: [(&str, &str); 17] = [
    ("String", "string"),
    ("Object", "object"),
    ("Boolean", "bool"),
    ("Byte", "byte"),
    ("SByte", "sbyte"),
    ("Char", "char"),
    ("Decimal", "decimal"),
    ("Double", "double"),
    ("Single", "float"),
    ("Int16", "short"),
    ("UInt16", "ushort"),
    ("Int32", "int"),
    ("UInt32", "uint"),
    ("Int64", "long"),
    ("UInt64", "ulong"),
    ("IntPtr", "nint"),
    ("UIntPtr", "nuint"),
];

/// The modifiers written before a parameter's type; `this`, `params` and `scoped` are no part of the type.
const MODIFIERS: [&str; 7] = ["this", "params", "scoped", "ref", "out", "in", "readonly"];

/// The parameter types `method` declares, read from its declaration (`csharp_parameter_list`), each normalized;
/// `None` when the list or one of its parameters can't be read.
pub(super) fn csharp_parameter_types(
    method: &Node,
    ctx: &dyn ResolutionContext,
) -> Option<Vec<String>> {
    let list = csharp_parameter_list(method, ctx)?;
    split_parameters(&list)
        .into_iter()
        .map(|param| parameter_type(param).map(|t| normalize_type(&t)))
        .collect()
}

/// The parameters of a list, at its top-level commas, blank ones left out.
fn split_parameters(list: &str) -> Vec<&str> {
    let mut params = Vec::new();
    let mut rest = list;
    loop {
        let comma = top_level_index(rest.as_bytes(), |i| rest.as_bytes()[i] == b',');
        let param = comma.map_or(rest, |c| &rest[..c]).trim();
        if !param.is_empty() {
            params.push(param);
        }
        let Some(comma) = comma else {
            return params;
        };
        rest = &rest[comma + 1..];
    }
}

/// A parameter's type as written: past its attributes and the modifiers that are no part of it, keeping `ref`, `out`,
/// `in` and `readonly`, and before its name and default value.
fn parameter_type(param: &str) -> Option<String> {
    let mut p = param.trim();
    while p.starts_with('[') {
        p = p[closing_bracket(p.as_bytes(), 0)? + 1..].trim();
    }
    let b = p.as_bytes();
    let assign = top_level_index(b, |i| {
        b[i] == b'='
            && !i
                .checked_sub(1)
                .is_some_and(|k| matches!(b[k], b'=' | b'!' | b'<' | b'>'))
            && !matches!(b.get(i + 1), Some(b'=' | b'>'))
    });
    let p = assign.map_or(p, |a| p[..a].trim());
    let mut ty = without_name(p)?;
    let mut kept = Vec::new();
    while let Some((word, rest)) = ty.split_once(|c: char| c.is_ascii_whitespace()) {
        if !MODIFIERS.contains(&word) {
            break;
        }
        if !matches!(word, "this" | "params" | "scoped") {
            kept.push(word);
        }
        ty = rest.trim_start();
    }
    (!ty.is_empty()).then(|| kept.into_iter().chain([ty]).collect::<Vec<_>>().join(" "))
}

/// The text before a parameter's trailing name (`@`-prefixed or not), which whitespace must separate from it.
fn without_name(p: &str) -> Option<&str> {
    let word_start = p.len()
        - p.bytes()
            .rev()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == b'_')
            .count();
    if !p
        .as_bytes()
        .get(word_start)
        .is_some_and(|c| c.is_ascii_alphabetic() || *c == b'_')
    {
        return None;
    }
    let before = p[..word_start]
        .strip_suffix('@')
        .unwrap_or(&p[..word_start]);
    let ty = before.trim_end();
    (ty.len() < before.len() && !ty.is_empty()).then_some(ty)
}

/// A type as overrides compare it: whitespace collapsed, alias and namespace qualifiers dropped
/// (`global::System.Collections.Generic.List<System.String>` is `List<string>`), BCL names as their keywords, and a
/// space kept only between two words (`ref int`).
fn normalize_type(ty: &str) -> String {
    let t = ty.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    let b = t.as_bytes();
    let is_word = |c: u8| c.is_ascii_alphanumeric() || c == b'_' || c == b'$';
    let mut out = String::with_capacity(t.len());
    let mut i = 0;
    while i < b.len() {
        if !is_word(b[i]) {
            let keep = b[i] != b' '
                || (i > 0 && is_word(b[i - 1]) && b.get(i + 1).is_some_and(|&c| is_word(c)));
            if keep {
                out.push(char::from(b[i]));
            }
            i += 1;
            continue;
        }
        let end = i + b[i..].iter().take_while(|&&c| is_word(c)).count();
        let word = &t[i..end];
        if let Some(next) = qualifier_end(b, end).filter(|_| !b[i].is_ascii_digit()) {
            i = next;
            continue;
        }
        out.push_str(
            CSHARP_KEYWORD_TYPES
                .iter()
                .find(|(bcl, _)| *bcl == word)
                .map_or(word, |(_, kw)| kw),
        );
        i = end;
    }
    out
}

/// Where the type a qualifier names starts, when the word ending at `end` is one: followed by `::`, or by `.` and a
/// name.
fn qualifier_end(b: &[u8], end: usize) -> Option<usize> {
    let skip = |mut i: usize| {
        while b.get(i) == Some(&b' ') {
            i += 1;
        }
        i
    };
    let at = skip(end);
    let after = if b[at..].starts_with(b"::") {
        skip(at + 2)
    } else if b.get(at) == Some(&b'.') {
        let next = skip(at + 1);
        b.get(next)
            .filter(|c| c.is_ascii_alphabetic() || matches!(c, b'_' | b'$'))?;
        next
    } else {
        return None;
    };
    Some(after)
}
