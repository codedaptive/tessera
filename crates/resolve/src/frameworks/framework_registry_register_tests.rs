use super::{test_support::Stub, FrameworkRegistry};
use std::sync::Arc;

// Fork src/resolution/frameworks/index.ts:50,59,61,68,76,79,82,86-90; replacement appends after the remaining defaults.
#[test]
fn zut_replacement_removes_the_old_position_and_appends_the_new_resolver() {
    let mut registry = FrameworkRegistry::default();
    registry.register(Arc::new(Stub {
        name: "swiftui",
        ..Default::default()
    }));
    assert_eq!(
        registry
            .all()
            .iter()
            .map(|framework| framework.name())
            .collect::<Vec<_>>(),
        [
            "express",
            "svelte",
            "sveltekit-router",
            "astro",
            "spring",
            "go",
            "rust",
            "uikit",
            "vapor",
            "swift-objc-bridge",
            "swiftui"
        ]
    );
    assert_eq!(
        registry
            .get("swiftui")
            .unwrap()
            .detect(&::resolve_base::context::MemoryContext::default()),
        Ok(true)
    );
}
