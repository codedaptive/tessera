//! `parse_specifier`: read one specifier of a `{ ... }` list.

use std::sync::OnceLock;

use regex::Regex;

use super::specifier::Specifier;
use super::unquote_specifier::unquote_specifier;

/// A name: an identifier, or an ES2022 string name (`"my-fn"`). TypeScript's `type` and Flow's `typeof` modifier may
/// precede it.
const NAME: &str =
    r#"(?:[$_\p{ID_Start}][$‌‍\p{ID_Continue}]*|"(?:[^"\\\n]|\\.)*"|'(?:[^'\\\n]|\\.)*')"#;

fn alias_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(&format!(r"^(?:type(?:of)?\s+)?({NAME})\s+as\s+({NAME})$"))
            .expect("static pattern")
    })
}

fn plain_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(&format!(r"^(?:type(?:of)?\s+)?({NAME})$")).expect("static pattern")
    })
}

/// One comment-free item of a list split by `split_specifier_list`: `a`, `a as b`, `"a-b" as c`, with the optional
/// `type`/`typeof` modifier. `type` alone, or `type as t`, is a specifier NAMED `type`. `None` for anything else.
pub(super) fn parse_specifier(raw: &str) -> Option<Specifier> {
    let item = raw.trim();
    if let Some(caps) = alias_re().captures(item) {
        return Some(Specifier {
            imported: unquote_specifier(&caps[1]),
            local: unquote_specifier(&caps[2]),
        });
    }
    let caps = plain_re().captures(item)?;
    let name = unquote_specifier(&caps[1]);
    Some(Specifier {
        imported: name.clone(),
        local: name,
    })
}
