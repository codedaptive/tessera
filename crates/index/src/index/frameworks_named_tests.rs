use super::frameworks_named::frameworks_named;

#[test]
fn names_are_selected_in_registry_order_and_unknown_names_are_dropped() {
    let names = vec!["vapor".into(), "unknown".into(), "swiftui".into()];
    let frameworks = frameworks_named(&names);
    assert_eq!(frameworks.iter().map(|f| f.name()).collect::<Vec<_>>(), ["swiftui", "vapor"]);
}
