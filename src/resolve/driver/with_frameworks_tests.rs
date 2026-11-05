use super::ReferenceResolver;
use crate::resolve::{
    context::MemoryContext,
    frameworks::{test_support::Stub, FrameworkRegistry},
};
use crate::shared::Language;
use std::sync::Arc;

#[test]
fn a_custom_registry_is_detected_without_mutating_other_resolvers() {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Stub {
        name: "custom",
        ..Default::default()
    }));
    let ctx = MemoryContext::default();
    let custom = ReferenceResolver::new(&ctx).with_frameworks(registry);
    assert_eq!(custom.frameworks_for(Language::Swift)[0].name(), "custom");
    assert!(ReferenceResolver::new(&ctx)
        .frameworks_for(Language::Swift)
        .is_empty());
}
