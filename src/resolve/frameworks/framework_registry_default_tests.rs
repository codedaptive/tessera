use super::FrameworkRegistry;

#[test]
fn framework_registry_default_holds_rust_then_the_swift_frameworks_then_the_swift_objc_bridge_in_order() {
    assert_eq!(
        FrameworkRegistry::default()
            .all()
            .iter()
            .map(|framework| framework.name())
            .collect::<Vec<_>>(),
        ["rust", "swiftui", "uikit", "vapor", "swift-objc-bridge"]
    );
}
