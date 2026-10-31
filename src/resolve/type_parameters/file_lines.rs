//! `file_lines`: a file's lines.

use crate::resolve::context::ResolutionContext;

/// The lines of the file at `path` (split at `\n` or `\r\n`), or `None` when it cannot be read.
pub(super) fn file_lines(ctx: &dyn ResolutionContext, path: &str) -> Option<Vec<String>> {
    let text = ctx.read_file(path)?;
    Some(
        text.split('\n')
            .map(|l| l.strip_suffix('\r').unwrap_or(l).to_string())
            .collect(),
    )
}
