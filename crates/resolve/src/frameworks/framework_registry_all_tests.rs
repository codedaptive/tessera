use super::FrameworkRegistry;

// Fork src/resolution/frameworks/index.ts:59-61,82,86-90; seven resolvers in the port's default registry.
#[test]
fn all_returns_an_independent_ordered_list() {
    let registry = FrameworkRegistry::default();
    let mut list = registry.all();
    list.clear();
    assert_eq!(registry.all().len(), 7);
}
