//! `method_name_strategy`: a member call guessed by its method's name.

use super::is_foreign_receiver_self_loop::is_foreign_receiver_self_loop;
use super::is_std_method_name::is_std_method_name;
use super::is_swift_std_name_kept::is_swift_std_name_kept;
use super::is_unnamed_test_double::is_unnamed_test_double;
use super::js_file_assigns_member::js_file_assigns_member;
use super::method_name_candidates::method_name_candidates;
use super::objc_lone_guess_allowed::objc_lone_guess_allowed;
use super::receiver_link::receiver_link;
use super::receiver_names_owner::receiver_names_owner;
use super::receiver_word_guess::receiver_word_guess;
use crate::js::is_js_family;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::types::ResolvedBy;
use ::resolve_base::types::ResolvedRef;
use ::resolve_base::types::UnresolvedRef;
use ::shared::Language;
use ::shared::Node;

fn guess(r: &UnresolvedRef, target: &Node, confidence: f64) -> ResolvedRef {
    let mut m = ResolvedRef::new(r, &target.id, confidence, ResolvedBy::InstanceMethod);
    m.by_name = true;
    m
}

/// Strategy 3 of the fork's `matchMethodCall` (name-matcher.ts:25314-25542), after the typed and class strategies had
/// their chance: the one method of the name (`method_name_candidates`) when nothing narrowed or scoped the set
/// (`is_lone_guess`) and the receiver is no untyped Python attribute chain (`self.a.b.go`, a receiver with a `.`;
/// :25407): 0.7, instance-method, by name. Among several, or one left after the lexical scope ruled others out or
/// called through such a chain, the receiver-word score's pick (`receiver_word_guess`): 0.65. Of the fork's
/// untyped-receiver languages (:25432-25435) Objective-C is gated here; its Ruby, CFML and PHP gates, Lua library and
/// C++ namespace rules come with those languages.
pub(crate) fn method_name_strategy(
    receiver: &str,
    method: &str,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
    imports: &JsImportResolver,
) -> Option<ResolvedRef> {
    let (targets, narrowed, scoped_out) = method_name_candidates(receiver, method, r, ctx, imports)?;
    let python_chain = r.language == Language::Python && receiver.contains('.');
    let own_receiver = matches!(receiver, "self" | "Self" | "this" | "base");
    let std_name = is_std_method_name(r.language, method) && !own_receiver;
    if let [only] = targets.as_slice() {
        if !narrowed && !scoped_out && !python_chain && is_lone_guess(only, receiver, method, std_name, r, ctx) {
            return (!is_foreign_receiver_self_loop(only, receiver, r)).then(|| guess(r, only, 0.7));
        }
    }
    let several = targets.len() > 1 || (targets.len() == 1 && (scoped_out || python_chain) && !narrowed);
    if !several {
        return None;
    }
    receiver_word_guess(targets, receiver, std_name, python_chain, r, ctx).map(|best| guess(r, &best, 0.65))
}

/// Whether the one method of the name may be guessed (name-matcher.ts:25415-25435): it is of the reference's
/// language; for the JS family, the calling file does not assign a function member of that name itself when the
/// method is elsewhere (`js_file_assigns_member`: the bundle's own `Sha256.prototype.update`); it is no unnamed test
/// double's; it is not a standard-library name (`sorted`, `map`, `setdefault`) on a receiver other than
/// `self`, `Self`, `this` or `base` that does not name its owner, unless a Swift member of an outside type the
/// project extends fits the call's labels (`is_swift_std_name_kept`: `xs.sorted(limit: 1)`); and an Objective-C
/// receiver, which nothing types, is the sender itself, named after the owner or of a type that reaches it
/// (`objc_lone_guess_allowed`, :25432-25434).
fn is_lone_guess(
    only: &Node,
    receiver: &str,
    method: &str,
    std_name: bool,
    r: &UnresolvedRef,
    ctx: &dyn ResolutionContext,
) -> bool {
    only.language == r.language
        && !(is_js_family(r.language)
            && only.file_path != r.file_path
            && js_file_assigns_member(&r.file_path, method, ctx))
        && !is_unnamed_test_double(only, receiver, r, ctx)
        && !(std_name && !receiver_names_owner(receiver_link(receiver), only) && !is_swift_std_name_kept(only, r, ctx))
        && (r.language != Language::Objc || objc_lone_guess_allowed(receiver, only, ctx))
}
