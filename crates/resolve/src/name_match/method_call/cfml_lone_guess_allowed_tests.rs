//! The CFML untyped-receiver gate on the one method of a name. Expected values from fork
//! name-matcher.ts:25432-25435 and :31757-31764.

use super::cfml_lone_guess_allowed::cfml_lone_guess_allowed;
use ::resolve_base::test_support::node;
use ::shared::Language;
use ::shared::Node;
use ::shared::NodeKind;

fn key_exists() -> Node {
    node("m", NodeKind::Method, "keyExists", "StructHelper::keyExists", "lib/StructHelper.cfc", Language::Cfscript, 2)
}

#[test]
fn zut_cfml_lone_guess_allowed() {
    for (receiver, allowed) in [
        ("this", true),
        ("structHelper", true),
        ("helper", true),
        ("server", false),
        ("variables.cache", false),
    ] {
        assert_eq!(cfml_lone_guess_allowed(receiver, &key_exists()), allowed, "{receiver}");
    }
}
