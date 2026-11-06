//! The method a call through a class reaches on it.

use super::class_strategy_method::class_strategy_method;
use crate::test_support::node_at;
use crate::test_support::swift_project;

const FILE: &str = "class Base {
    func check() {}
}
class Store: Base {
    func save() {}
    class Inner {
        func save() {}
    }
}
";

#[test]
fn its_own_method_then_an_inherited_one() {
    let ctx = swift_project(&[("Sources/A/S.swift", FILE)]);
    let store = node_at(&ctx, "Sources/A/S.swift", 4);
    let save = class_strategy_method(&store, "save", &ctx).expect("save");
    assert_eq!(save.qualified_name, "Store::save");
    let check = class_strategy_method(&store, "check", &ctx).expect("check");
    assert_eq!(check.qualified_name, "Base::check");
    assert!(class_strategy_method(&store, "gone", &ctx).is_none());
}

#[test]
fn a_nested_class_reaches_its_own_method() {
    let ctx = swift_project(&[("Sources/A/S.swift", FILE)]);
    let inner = node_at(&ctx, "Sources/A/S.swift", 6);
    let save = class_strategy_method(&inner, "save", &ctx).expect("save");
    assert_eq!(save.qualified_name, "Store::Inner::save");
}
