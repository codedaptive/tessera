use super::{test_support::Stub, FrameworkRegistry};
use ::shared::Language;
use std::sync::Arc;

fn names(registry: &FrameworkRegistry) -> Vec<String> {
    registry
        .all()
        .iter()
        .map(|framework| framework.name().to_string())
        .collect()
}

// Fork src/resolution/frameworks/index.ts:50,59,61,66,68,76,79,82,86-90; replacement appends after the remaining defaults.
#[test]
fn zut_replacement_removes_the_old_position_and_appends_the_new_resolver() {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Stub {
        name: "swiftui",
        ..Default::default()
    }));
    assert_eq!(
        names(&registry),
        [
            "express",
            "svelte",
            "sveltekit-router",
            "vue-router",
            "astro",
            "spring",
            "go",
            "rust",
            "uikit",
            "vapor",
            "swift-objc-bridge",
            "swiftui"
        ]
    );
    assert_eq!(
        registry
            .get("swiftui")
            .unwrap()
            .detect(&::resolve_base::context::MemoryContext::default()),
        Ok(true)
    );
}

// Fork src/resolution/frameworks/index.ts:50,59,61,66,68,76,79,82,86-90; a new name appends after the defaults.
#[test]
fn zut_register_appends_a_new_name_after_the_defaults() {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Stub {
        name: "custom",
        ..Default::default()
    }));
    assert_eq!(
        names(&registry),
        [
            "express",
            "svelte",
            "sveltekit-router",
            "vue-router",
            "astro",
            "spring",
            "go",
            "rust",
            "swiftui",
            "uikit",
            "vapor",
            "swift-objc-bridge",
            "custom"
        ]
    );
}

// Fork src/resolution/frameworks/index.ts:50,59,61,66,68,76,79,82,86-90; the same name is removed, then the newcomer appended.
#[test]
fn zut_register_replaces_a_resolver_of_the_same_name_by_removing_it_then_appending() {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Stub {
        name: "swiftui",
        languages: Some(vec![Language::Rust]),
        ..Default::default()
    }));
    assert_eq!(
        names(&registry),
        [
            "express",
            "svelte",
            "sveltekit-router",
            "vue-router",
            "astro",
            "spring",
            "go",
            "rust",
            "uikit",
            "vapor",
            "swift-objc-bridge",
            "swiftui"
        ]
    );
    let replacement = registry.get("swiftui").expect("the replacement");
    assert_eq!(replacement.languages(), Some(&[Language::Rust][..]));
}
