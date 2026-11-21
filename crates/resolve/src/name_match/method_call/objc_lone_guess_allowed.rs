//! `objc_lone_guess_allowed`: may an Objective-C receiver take the one method of a name?

use super::shares_receiver_word::shares_receiver_word;
use crate::objc::objc_receiver_reaches;
use ::resolve_base::context::ResolutionContext;
use ::shared::Node;

/// Whether the one method of a name, `only`, may be guessed for an Objective-C call on `receiver`, which nothing types
/// (fork name-matcher.ts:25432-25434, its untyped-receiver gate): the receiver is the sender itself (`self`,
/// `self.class`, `this`, `super`, `weakSelf`, `strong_self`, case aside), is named after the method's owner
/// (`shares_receiver_word`), or its class or property type reaches the owner (`objc_receiver_reaches`).
pub(crate) fn objc_lone_guess_allowed(receiver: &str, only: &Node, ctx: &dyn ResolutionContext) -> bool {
    matches!(
        receiver.to_ascii_lowercase().as_str(),
        "self" | "self.class" | "this" | "super" | "weakself" | "weak_self" | "strongself" | "strong_self"
    ) || shares_receiver_word(receiver, only)
        || objc_receiver_reaches(receiver, only, ctx)
}
