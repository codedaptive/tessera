use super::{ImportStrategy, ReferenceResolver};
use crate::resolve::{
    context::{MemoryContext, ResolutionContext},
    frameworks::{
        test_support::{reference, Stub},
        FrameworkRegistry,
    },
    types::{ResolvedBy, ResolvedRef, UnresolvedRef},
};
use std::sync::Arc;

struct Imported(f64);
impl ImportStrategy for Imported {
    fn resolve_via_import(
        &self,
        r: &UnresolvedRef,
        _ctx: &dyn ResolutionContext,
    ) -> Option<ResolvedRef> {
        Some(ResolvedRef::new(
            r,
            "import-target",
            self.0,
            ResolvedBy::Import,
        ))
    }
    fn admits(&self, _r: &UnresolvedRef, _ctx: &dyn ResolutionContext) -> bool {
        true
    }
}

#[test]
fn low_imports_compete_after_frameworks_and_equal_confidence_keeps_the_framework() {
    for (fw, imp, expected) in [
        (0.8, 0.7, "framework-target"),
        (0.7, 0.8, "import-target"),
        (0.8, 0.8, "framework-target"),
        (0.85, 0.9, "import-target"),
    ] {
        let r = reference("claimed");
        let mut registry = FrameworkRegistry::default();
        registry.register(Arc::new(Stub {
            claims: true,
            answer: Some(ResolvedRef::new(
                &r,
                "framework-target",
                fw,
                ResolvedBy::Framework,
            )),
            ..Default::default()
        }));
        let ctx = MemoryContext::default();
        let imports = Imported(imp);
        let resolver = ReferenceResolver::new(&ctx)
            .with_frameworks(registry)
            .with_imports(&imports);
        assert_eq!(
            resolver
                .resolve_framework_or_ordinary(&r)
                .unwrap()
                .target_node_id,
            expected
        );
    }
}
