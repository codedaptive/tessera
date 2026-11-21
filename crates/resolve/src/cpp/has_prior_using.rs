//! `has_prior_using`: whether a C or C++ file writes a `using` or a namespace alias before a line.

use super::cpp_using_memo::CppUsingMemo;
use ::resolve_base::context::ResolutionContext;

/// Whether `file`, comments blanked, starts a `using` declaration or directive or a namespace alias on a line before
/// `line` (fork `usingsIn` filtered to `u.line < site.line`, cpp-supertypes.ts:286), read once per file through
/// `usings`. Any of them can change what an unqualified name means, and the lookup through them is not ported.
pub(super) fn has_prior_using(
    file: &str,
    line: u32,
    ctx: &dyn ResolutionContext,
    usings: &CppUsingMemo,
) -> bool {
    usings.using_lines(file, ctx).iter().any(|&at| at < line as usize)
}
