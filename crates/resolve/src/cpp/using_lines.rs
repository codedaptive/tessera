//! `using_lines`: the lines a C or C++ file writes a `using` or a namespace alias on.

use std::sync::LazyLock;

use ::resolve_base::context::ResolutionContext;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};
use regex::Regex;

/// The fork's `USING` (cpp-supertypes.ts:475-481): a `using namespace` directive, a `using a::b;` declaration or a
/// `namespace x = a::b;` alias. `\w` is spelled ASCII, as JavaScript's is, and `\s` is JavaScript's too (U+FEFF is a
/// space, U+0085 is not), where the `regex` crate's `\s` is Unicode White_Space.
static USING: LazyLock<Option<Regex>> = LazyLock::new(|| {
    const PATH: &str = r"(?:::\s*)?[A-Za-z_][A-Za-z0-9_]*(?:\s*::\s*[A-Za-z_][A-Za-z0-9_]*)*";
    Regex::new(&format!(
        r"\busing\s+namespace\s+{PATH}\s*;|\busing\s+{PATH}\s*::\s*[A-Za-z_][A-Za-z0-9_]*\s*;|\bnamespace\s+[A-Za-z_][A-Za-z0-9_]*\s*=\s*{PATH}\s*;"
    )
    .replace(r"\s", r"[\s\x{FEFF}&&[^\x{85}]]"))
    .ok()
});

/// The 1-based line each `using` declaration or directive or namespace alias of `file` starts on, comments blanked,
/// in file order; empty for a file that cannot be read (fork `usingsIn`, cpp-supertypes.ts:484-510, of which only each
/// one's line is kept: the lookup through them is not ported).
pub(super) fn using_lines(file: &str, ctx: &dyn ResolutionContext) -> Vec<usize> {
    let (Some(using), Some(source)) = (USING.as_ref(), ctx.read_file(file)) else {
        return Vec::new();
    };
    let text = strip_comments_for_regex(&source, CommentLang::Cpp);
    let (mut line, mut at) = (1, 0);
    using
        .find_iter(&text)
        .map(|m| {
            line += text[at..m.start()].bytes().filter(|&b| b == b'\n').count();
            at = m.start();
            line
        })
        .collect()
}
