use super::FrameworkRegistry;

#[test]
fn all_returns_an_independent_ordered_list() {
    let registry = FrameworkRegistry::default();
    let mut list = registry.all();
    list.clear();
    assert_eq!(registry.all().len(), 5);
}
