//! The Ruby untyped-receiver gate on the one method of a name. Expected values from fork
//! name-matcher.ts:25409-25414, 25432-25435 and :31764.

use super::ruby_lone_guess_allowed::ruby_lone_guess_allowed;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn zut_ruby_lone_guess_allowed() {
    let encrypt =
        node("m", NodeKind::Method, "legacy_encrypt", "WebPush::WebPushRequest::legacy_encrypt", "lib/r.rb", Language::Ruby, 2);
    for (receiver, allowed) in [
        ("self", true),
        ("self.class", true),
        ("web_push_request", true),
        ("request", true),
        ("HashConversions", false),
        ("node", false),
        ("value", false),
    ] {
        assert_eq!(ruby_lone_guess_allowed(receiver, &encrypt), allowed, "{receiver}");
    }
}
