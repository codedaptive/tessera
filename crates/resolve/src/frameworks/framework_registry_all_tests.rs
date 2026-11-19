use super::FrameworkRegistry;

// Fork src/resolution/frameworks/index.ts:50,59,61,66,68,76,79,82,86-90; twelve resolvers in the port's default registry.
#[test]
fn zut_all_returns_an_independent_ordered_list() {
    let registry = FrameworkRegistry::default();
    let mut list = registry.all();
    list.clear();
    assert_eq!(registry.all().len(), 12);
}
