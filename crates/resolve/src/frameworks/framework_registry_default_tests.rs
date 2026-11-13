use super::FrameworkRegistry;

// Fork src/resolution/frameworks/index.ts:59,82.
#[test]
fn framework_registry_default_holds_svelte_first_then_rust_and_the_swift_frameworks() {
    assert_eq!(
        FrameworkRegistry::default()
            .all()
            .iter()
            .map(|framework| framework.name())
            .collect::<Vec<_>>(),
        ["svelte", "rust", "swiftui", "uikit", "vapor", "swift-objc-bridge"]
    );
}
