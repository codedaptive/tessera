use super::VaporFramework;
use crate::resolve::frameworks::FrameworkResolver;

#[test]
fn only_ascii_encoded_handlers_are_claimed() {
    for name in ["@index", "Type@method", "API.Type@method"] {
        assert!(VaporFramework.claims_reference(name), "{name}");
    }
    for name in [
        "index",
        "Type.method",
        "Type@",
        "Åpi@method",
        "Type@méthod",
        "API..Type@method",
    ] {
        assert!(!VaporFramework.claims_reference(name), "{name}");
    }
}
