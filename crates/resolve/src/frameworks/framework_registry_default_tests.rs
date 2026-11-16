use super::FrameworkRegistry;

// Fork src/resolution/frameworks/index.ts:50,59,61,79,82,86-90.
#[test]
fn zut_framework_registry_default_holds_svelte_then_sveltekit_then_rust_and_swift() {
    assert_eq!(
        FrameworkRegistry::default()
            .all()
            .iter()
            .map(|framework| framework.name())
            .collect::<Vec<_>>(),
        ["express", "svelte", "sveltekit-router", "go", "rust", "swiftui", "uikit", "vapor", "swift-objc-bridge"]
    );
}
