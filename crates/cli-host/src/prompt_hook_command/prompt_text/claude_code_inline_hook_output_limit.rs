//! `CLAUDE_CODE_INLINE_HOOK_OUTPUT_LIMIT`: the hook output size Claude Code still shows inline.

/// Claude Code saves `UserPromptSubmit` hook output longer than this many characters to a file and shows the model
/// a ~2 KB preview instead (fork #1694, measured on Claude Code 2.1.261; the hooks reference documents a
/// 10,000-character cap on hook output strings).
pub(crate) const CLAUDE_CODE_INLINE_HOOK_OUTPUT_LIMIT: usize = 10_000;
