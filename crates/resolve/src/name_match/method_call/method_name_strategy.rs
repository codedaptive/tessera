//! `method_name_strategy`: a member call guessed by its method's name.

use super::is_foreign_receiver_self_loop::is_foreign_receiver_self_loop;
use super::is_std_method_name::is_std_method_name;
use super::is_unnamed_test_double::is_unnamed_test_double;
use super::method_name_candidates::method_name_candidates;
use super::receiver_link::receiver_link;
use super::receiver_names_owner::receiver_names_owner;
use super::receiver_word_guess::receiver_word_guess;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Node;

fn guess(r: &UnresolvedRef, target: &Node, confidence: f64) -> ResolvedRef {
    let mut m = ResolvedRef::new(r, &target.id, confidence, ResolvedBy::InstanceMethod);
    m.by_name = true;
    m
}

/// Strategy 3 of the fork's `matchMethodCall`, after the typed and class strategies had their chance: the one method
/// of the name (`method_name_candidates`) when nothing narrowed or scoped the set, it is of the reference's language,
/// no unnamed test double's, not a standard-library name (`sorted`, `map`) on a receiver that does not name its owner,
/// and not the caller itself through another object: 0.7, instance-method, by name. Among several (or one left after
/// the lexical scope ruled others out), the receiver-word score's pick (`receiver_word_guess`): 0.65. The fork's
/// untyped-receiver languages (Ruby, CFML, Objective-C, PHP), Lua library and C++ namespace rules come with those
/// languages.
pub(crate) fn method_name_strategy(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> Option<ResolvedRef> {
    let (targets, narrowed, scoped_out) = method_name_candidates(method, r, ctx)?;
    let own_receiver = matches!(receiver, "self" | "Self" | "this" | "base");
    let std_name = is_std_method_name(r.language, method) && !own_receiver;
    if let [only] = targets.as_slice() {
        let lone = !narrowed
            && !scoped_out
            && only.language == r.language
            && !is_unnamed_test_double(only, receiver, r, ctx)
            && !(std_name && !receiver_names_owner(receiver_link(receiver), only));
        if lone {
            return (!is_foreign_receiver_self_loop(only, receiver, r))
                .then(|| guess(r, only, 0.7));
        }
    }
    let several = targets.len() > 1 || (targets.len() == 1 && scoped_out && !narrowed);
    if !several {
        return None;
    }
    receiver_word_guess(targets, receiver, std_name, r, ctx).map(|best| guess(r, &best, 0.65))
}
