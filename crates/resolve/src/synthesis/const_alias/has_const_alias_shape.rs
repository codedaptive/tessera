//! `has_const_alias_shape`: the const-alias pass's input gate (4fdda779 const-alias-synthesizer.ts:232-240).

use std::sync::OnceLock;

use regex::Regex;

/// The fork's `JS_FILE` (:232).
fn js_file_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\.[cm]?[jt]sx?$").expect("literal regex"))
}

/// The fork's multiline `ALIAS_SHAPE` (:235), its `\w` written ASCII. JavaScript's multiline `^` and `$` also meet a
/// `\r`, U+2028 and U+2029, where Rust's meet only `\n`: the line start takes those as a character before it, and the
/// line end as a character it stops on, which is the same answer for a yes-or-no match.
fn alias_shape_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| {
        Regex::new(
            r"(?m)(?:^|[\r\x{2028}\x{2029}])[ \t]*(?:export[ \t]+)?(?:const|let|var)[ \t]+[A-Za-z0-9_$]+[^=\n;]*=[ \t\r\n]*[(A-Za-z_$][^;\n(]*(?:[;\n\r\x{2028}\x{2029}]|$)",
        )
        .expect("literal regex")
    })
}

/// Whether a JavaScript or TypeScript file may declare an alias: a declaration at the start of a line whose value
/// opens with a name or a paren and has no call on that line. A false yes costs one refresh, so it stays loose
/// (fork :234-240).
pub(crate) fn has_const_alias_shape(file_path: &str, content: &str) -> bool {
    js_file_re().is_match(file_path) && alias_shape_re().is_match(content)
}
