//! `is_minified_script`: is a file a minified or bundled script?

use crate::extract::is_minified_content;
use crate::resolve::context::ResolutionContext;

/// Whether `file_path` is a minified or bundled script (fork `isMinifiedScript`): a `.js`, `.mjs` or `.cjs` file (any
/// case) named `*.min.js` / `*-min.mjs`, or whose text the extractor's `is_minified_content` reads as one. Read per
/// call: the fork memoises per context, which changes no answer.
pub(crate) fn is_minified_script(file_path: &str, ctx: &dyn ResolutionContext) -> bool {
    let lower = file_path.to_lowercase();
    if ![".js", ".mjs", ".cjs"]
        .iter()
        .any(|ext| lower.ends_with(ext))
    {
        return false;
    }
    let named = [".min.js", "-min.js", ".min.mjs", "-min.mjs"]
        .iter()
        .any(|suffix| lower.ends_with(suffix));
    named || is_minified_content(file_path, &ctx.read_file(file_path).unwrap_or_default())
}
