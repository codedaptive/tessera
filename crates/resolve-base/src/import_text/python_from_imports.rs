//! `python_from_imports`: the `from X import ...` statements of Python text (fork `pythonFromImports`,
//! import-resolver.ts:2251-2273 at 4fdda779).

use std::sync::OnceLock;

use regex::Regex;

/// One `from <source> import <list>` statement.
pub(super) struct PythonFromImport {
    /// The module as written: relative dots then the dotted path (`..pkg.impl`, `.`).
    pub(super) source: String,
    /// Each plain name in the list as (name, alias); the alias is the name when there is no `as`.
    pub(super) names: Vec<(String, String)>,
    /// The list holds `*`.
    pub(super) star: bool,
}

/// JavaScript's `\s` (and what `String.prototype.trim` strips), spelled out because Rust's `\s` is Unicode
/// White_Space: that adds U+0085 and leaves out U+FEFF.
const JS_SPACE: &str = r"[\t\n\x0B\x0C\r \x{A0}\x{1680}\x{2000}-\x{200A}\x{2028}\x{2029}\x{202F}\x{205F}\x{3000}\x{FEFF}]";

/// A statement: `source` in group 1, the list in group 2 (a parenthesised list across lines, or the rest of the
/// line with backslash continuations, up to a `;`). `\w` is ASCII as in JavaScript. A line starts after `\n`, `\r`,
/// U+2028 or U+2029, JavaScript's line terminators; the separator is consumed before `from`, which is harmless since
/// only the groups are read.
fn from_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?m)(?:^|[\r\x{2028}\x{2029}])[ \t]*from[ \t]+(\.*[A-Za-z0-9_.]*)[ \t]+import[ \t]*(\([^)]*\)|(?:[^\n\\;]|\\\r?\n)+)",
        )
        .expect("the from-import pattern is a valid regex")
    })
}

/// One list item, trimmed of JavaScript whitespace: `*` in group 1, or a name in group 2 with its alias in group 3.
fn item_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        let pattern = format!(
            r"^{s}*(?:(\*)|([A-Za-z0-9_]+)(?:{s}+as{s}+([A-Za-z0-9_]+))?){s}*$",
            s = JS_SPACE
        );
        Regex::new(&pattern).expect("the from-import item pattern is a valid regex")
    })
}

fn continuation_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\\\r?\n").expect("the continuation pattern is a valid regex"))
}

/// Every `from X import ...` statement of `code`, in source order. A statement with an empty source is skipped; a
/// list item that is neither `*` nor `name` / `name as alias` is dropped (a dotted name, say).
pub(super) fn python_from_imports(code: &str) -> Vec<PythonFromImport> {
    from_re()
        .captures_iter(code)
        .filter(|m| !m[1].is_empty())
        .map(|m| {
            let raw = &m[2];
            let raw = raw.strip_prefix('(').unwrap_or(raw);
            let raw = raw.strip_suffix(')').unwrap_or(raw);
            let list = continuation_re().replace_all(raw, " ");
            let mut statement = PythonFromImport { source: m[1].to_string(), names: Vec::new(), star: false };
            for item in list.split(',').filter_map(|raw| item_re().captures(raw)) {
                match item.get(2) {
                    None => statement.star = true,
                    Some(name) => {
                        let alias = item.get(3).unwrap_or(name);
                        statement.names.push((name.as_str().to_string(), alias.as_str().to_string()));
                    }
                }
            }
            statement
        })
        .collect()
}
