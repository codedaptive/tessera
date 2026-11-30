use super::FrameworkRegistry;

// Fork src/resolution/frameworks/index.ts:50,59,61,66,68,76,79,82,86-90,102,104.
#[test]
fn zut_framework_registry_default_holds_the_fourteen_resolvers_in_fork_order() {
    assert_eq!(
        FrameworkRegistry::default()
            .all()
            .iter()
            .map(|framework| framework.name())
            .collect::<Vec<_>>(),
        ["express", "svelte", "sveltekit-router", "vue-router", "astro", "spring", "go", "rust", "swiftui", "uikit", "vapor", "swift-objc-bridge", "cics", "terraform"]
    );
}
