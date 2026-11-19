//! Global registry contracts: a registry's append and replace by name, starting from the default registry's eleven
//! scoped resolvers in fork order (fork frameworks/index.ts:50,59,61,68,76,79,82,86-90).

use std::sync::Arc;

use ::resolve::frameworks::FrameworkRegistry;
use ::shared::Language;

use crate::frameworks_support::Fake;

fn names(registry: &FrameworkRegistry) -> Vec<String> {
    registry
        .all()
        .iter()
        .map(|f| f.name().to_string())
        .collect()
}

#[test]
fn rit_register_appends_a_new_name_after_the_defaults() {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Fake::new("custom")));
    assert_eq!(
        names(&registry),
        ["express", "svelte", "sveltekit-router", "astro", "spring", "go", "rust", "swiftui", "uikit", "vapor", "swift-objc-bridge", "custom"]
    );
}

#[test]
fn rit_register_replaces_a_resolver_of_the_same_name_by_removing_it_then_appending() {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Fake::new("swiftui").languages(&[Language::Rust])));
    assert_eq!(
        names(&registry),
        ["express", "svelte", "sveltekit-router", "astro", "spring", "go", "rust", "uikit", "vapor", "swift-objc-bridge", "swiftui"]
    );
    let replacement = registry.get("swiftui").expect("the replacement");
    assert_eq!(replacement.languages(), Some(&[Language::Rust][..]));
}

