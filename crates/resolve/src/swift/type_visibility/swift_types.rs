//! `SwiftTypes`: the graph and the memo the Swift type-visibility rules read.

use super::swift_memo::SwiftMemo;
use ::resolve_base::context::ResolutionContext;

/// A view of the graph for the Swift type-visibility rules (fork `swift-type-visibility.ts`); each rule is a method of
/// it, in a file of its own.
#[derive(Clone, Copy)]
pub(crate) struct SwiftTypes<'a> {
    pub(super) ctx: &'a dyn ResolutionContext,
    pub(super) memo: &'a SwiftMemo,
}

impl<'a> SwiftTypes<'a> {
    /// The rules over `ctx`, remembering in `memo`.
    pub(crate) fn new(ctx: &'a dyn ResolutionContext, memo: &'a SwiftMemo) -> Self {
        SwiftTypes { ctx, memo }
    }
}
