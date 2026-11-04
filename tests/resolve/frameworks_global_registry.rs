//! Global registry contracts: the default registry's five scoped resolvers in fork order, and a registry's append and
//! replace by name.

use std::sync::Arc;

use tessera::resolve::frameworks::FrameworkRegistry;
use tessera::shared::Language;

use crate::frameworks_support::Fake;

fn names(registry: &FrameworkRegistry) -> Vec<String> {
    registry
        .all()
        .iter()
        .map(|f| f.name().to_string())
        .collect()
}

#[test]
fn the_default_registry_holds_the_five_scoped_resolvers_in_order() {
    assert_eq!(
        names(&FrameworkRegistry::default()),
        ["rust", "swiftui", "uikit", "vapor", "swift-objc-bridge"]
    );
}

#[test]
fn register_appends_a_new_name_after_the_defaults() {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Fake::new("custom")));
    assert_eq!(
        names(&registry),
        ["rust", "swiftui", "uikit", "vapor", "swift-objc-bridge", "custom"]
    );
}

#[test]
fn register_replaces_a_resolver_of_the_same_name_by_removing_it_then_appending() {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Fake::new("swiftui").languages(&[Language::Rust])));
    assert_eq!(
        names(&registry),
        ["rust", "uikit", "vapor", "swift-objc-bridge", "swiftui"]
    );
    let replacement = registry.get("swiftui").expect("the replacement");
    assert_eq!(replacement.languages(), Some(&[Language::Rust][..]));
}

