use super::FrameworkRegistry;

#[test]
fn default_registers_only_the_implemented_swift_frameworks_in_order() {
    assert_eq!(
        FrameworkRegistry::default()
            .all()
            .iter()
            .map(|framework| framework.name())
            .collect::<Vec<_>>(),
        ["swiftui", "uikit", "vapor"]
    );
}
