//! `vb_code_lines`: a file's lines as VB.NET code.

use ::resolve_base::context::ResolutionContext;

use super::vb_code;

/// A file's lines, each as `vb_code` gives it (fork `codeLines`, vbnet-receivers.ts:200-212); empty when the file
/// cannot be read.
pub(crate) fn vb_code_lines(file: &str, ctx: &dyn ResolutionContext) -> Vec<String> {
    ctx.read_lines(file)
        .map(|lines| lines.iter().map(|line| vb_code(line)).collect())
        .unwrap_or_default()
}
