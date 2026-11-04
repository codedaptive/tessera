//! Result of a language's import hook: absent, present but declined, or handled.

use crate::extract::tree_sitter::ImportInfo;

/// `Option<ImportInfo>` cannot tell an absent hook from one that declined, and their fallbacks differ
/// (f2b04c92 tree-sitter.ts:4768-4839).
pub(crate) enum ImportHookOutcome {
    Absent,
    Declined,
    Handled(ImportInfo),
}
