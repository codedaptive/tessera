use super::is_rust_item_visible_from::is_rust_item_visible_from;
use ::resolve_base::test_support::node;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;
use ::shared::Visibility;

#[test]
fn a_private_item_is_its_modules_and_those_inside_it() {
    let mut alias = node("r", NodeKind::TypeAlias, "Result", "Result", "src/build/patch.rs", Language::Rust, 3);
    alias.visibility = Some(Visibility::Private);
    let from = |file: &str| uref("f", "Result", ReferenceKind::Edge(EdgeKind::References), file, Language::Rust, 1);
    assert!(is_rust_item_visible_from(&alias, &from("src/build/patch.rs")));
    assert!(is_rust_item_visible_from(&alias, &from("src/build/patch/jump.rs")));
    assert!(!is_rust_item_visible_from(&alias, &from("src/serve.rs")));
    alias.visibility = Some(Visibility::Public);
    assert!(is_rust_item_visible_from(&alias, &from("src/serve.rs")));
}
