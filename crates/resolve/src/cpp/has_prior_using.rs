//! `has_prior_using`: whether a C or C++ file writes a `using` or a namespace alias before a line.

use std::sync::LazyLock;

use ::resolve_base::context::ResolutionContext;
use ::strip_comments::strip_comments::{strip_comments_for_regex, CommentLang};
use regex::Regex;

/// The fork's `USING` (cpp-supertypes.ts:475-481): a `using namespace` directive, a `using a::b;` declaration or a
/// `namespace x = a::b;` alias. `\w` is spelled ASCII, as JavaScript's is.
static USING: LazyLock<Option<Regex>> = LazyLock::new(|| {
    const PATH: &str = r"(?:::\s*)?[A-Za-z_][A-Za-z0-9_]*(?:\s*::\s*[A-Za-z_][A-Za-z0-9_]*)*";
    Regex::new(&format!(
        r"\busing\s+namespace\s+{PATH}\s*;|\busing\s+{PATH}\s*::\s*[A-Za-z_][A-Za-z0-9_]*\s*;|\bnamespace\s+[A-Za-z_][A-Za-z0-9_]*\s*=\s*{PATH}\s*;"
    ))
    .ok()
});

/// Whether `file`, comments blanked, starts a `using` declaration or directive or a namespace alias on a line before
/// `line` (fork `usingsIn` filtered to `u.line < site.line`, cpp-supertypes.ts:286). Any of them can change what an
/// unqualified name means, and the lookup through them is not ported.
pub(super) fn has_prior_using(file: &str, line: u32, ctx: &dyn ResolutionContext) -> bool {
    let (Some(using), Some(source)) = (USING.as_ref(), ctx.read_file(file)) else {
        return false;
    };
    let text = strip_comments_for_regex(&source, CommentLang::Cpp);
    using.find_iter(&text).any(|m| {
        let at = 1 + text[..m.start()].bytes().filter(|&b| b == b'\n').count();
        at < line as usize
    })
}
