//! `HookAnswer`: what an explore gave the hook.

/// The explore answer the hook may inject: whether the tool answered with an error, and its first content text
/// (empty when it had none), with the worktree notice already in front of a non-error answer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct HookAnswer {
    pub is_error: bool,
    pub text: String,
}
