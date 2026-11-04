//! Initializer roots a custom `visit_node` hook walked during one invocation.

use super::WalkedSyntaxIds;

/// One frame per main-visitor hook call (f2b04c92 tree-sitter.ts:1558-1577, 2232-2252). A handled node's
/// fallback scan skips these roots; a declined node discards them.
#[derive(Default)]
pub(crate) struct HookCaptureFrame {
    pub walked: WalkedSyntaxIds,
}
