//! `ts_this_field_parts`: the field and method of a JS-family call written on `this.<field>`.

use regex::Regex;
use ::shared::Language;
use std::sync::LazyLock;

// Fork `name-matcher.ts:24401` (the JS-family `dotMatch`), with JavaScript's ASCII `\w` written out (Rust's `\w` is
// Unicode); a compile error splits no name.
static DOT_MATCH: LazyLock<Result<Regex, regex::Error>> =
    LazyLock::new(|| Regex::new(r"^([0-9A-Za-z_.]+)\.([0-9A-Za-z_$]+)$"));

/// `(field, method)` of a TypeScript, JavaScript, TSX or JSX reference named `this.<field>.<method>` (fork
/// `name-matcher.ts:24401` splits the name, the `this.` branch :24966-24971 takes these four languages, not Vue,
/// Svelte or Astro). The field is the receiver after `this.`: it may be empty or hold further `.` links, which
/// `match_ts_this_field_call` declines. None for any other language or name.
pub(crate) fn ts_this_field_parts(name: &str, language: Language) -> Option<(&str, &str)> {
    if !matches!(language, Language::Typescript | Language::Javascript | Language::Tsx | Language::Jsx) {
        return None;
    }
    let parts = DOT_MATCH.as_ref().ok()?.captures(name)?;
    let field = parts.get(1)?.as_str().strip_prefix("this.")?;
    Some((field, parts.get(2)?.as_str()))
}
