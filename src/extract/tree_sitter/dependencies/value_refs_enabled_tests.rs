use super::value_refs_enabled;
use crate::shared::Language;
#[test]
fn erlang_and_cpp_are_outside_the_pinned_value_gate() {
    assert!(!value_refs_enabled(Language::Erlang));
    assert!(!value_refs_enabled(Language::Cpp));
    assert!(!value_refs_enabled(Language::Unknown));
    assert_eq!(
        value_refs_enabled(Language::Typescript),
        std::env::var_os("CODEGRAPH_VALUE_REFS").is_none_or(|v| v != "0")
    );
}
