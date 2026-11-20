//! `call_site_text`: the text of a call site, from its column over up to a dozen lines.

use ::resolve_base::context::ResolutionContext;

/// The lines of `file` from line `line` (1-based) over up to a dozen, joined by `\n` with each line's `\r` dropped, read
/// from byte `column` on, moved back to a character boundary (fork name-matcher
/// `lines.slice(line - 1, line + 11).join('\n')` in `cppParenListAfter` (:33130), the column applied in
/// `cppOpeningParenAfter` (:33139), and `.slice(column)` in `isSwiftStdNameKept` (:7619)); `None` when the file cannot
/// be read.
pub(crate) fn call_site_text(file: &str, line: u32, column: u32, ctx: &dyn ResolutionContext) -> Option<String> {
    let text = ctx.read_file(file)?;
    let mut window = text
        .split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .skip((line as usize).saturating_sub(1))
        .take(12)
        .collect::<Vec<&str>>()
        .join("\n");
    let mut from = (column as usize).min(window.len());
    while !window.is_char_boundary(from) {
        from -= 1;
    }
    Some(window.split_off(from))
}
