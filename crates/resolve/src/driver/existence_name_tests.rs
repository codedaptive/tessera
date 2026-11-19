//! The pre-filter's lookup name preserves language-specific reference spelling rules.

use super::existence_name::existence_name;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

fn lookup(name: &str, language: Language) -> String {
    existence_name(&uref("caller", name, EdgeKind::Calls.into(), "file", language, 1)).into_owned()
}

#[test]
fn zut_arkts_attribute_loses_one_leading_dot() {
    assert_eq!(lookup(".titleStyle", Language::Arkts), "titleStyle");
}

#[test]
fn zut_arkts_bare_name_is_unchanged() {
    assert_eq!(lookup("titleStyle", Language::Arkts), "titleStyle");
}

#[test]
fn zut_arkts_only_one_dot_is_removed() {
    assert_eq!(lookup("..x", Language::Arkts), ".x");
}

#[test]
fn zut_typescript_leading_dot_is_unchanged() {
    assert_eq!(lookup(".titleStyle", Language::Typescript), ".titleStyle");
}

#[test]
fn zut_erlang_arity_is_removed() {
    assert_eq!(lookup("f/2", Language::Erlang), "f");
}
