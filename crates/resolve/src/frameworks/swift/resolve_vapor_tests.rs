use super::resolve_vapor::resolve_vapor;
use ::resolve_base::context::MemoryContext;
use crate::frameworks::test_support::reference;
use crate::frameworks::test_support::target;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn pascal_model_precedes_middleware_but_a_struct_can_reach_the_middleware_branch() {
    for (kind, confidence) in [(NodeKind::Class, 0.75), (NodeKind::Struct, 0.8)] {
        let mut ctx = MemoryContext::default();
        ctx.add_node(target("AuthMiddleware", kind, "App/Middleware/Auth.swift"));
        let mut r = reference("AuthMiddleware");
        assert_eq!(resolve_vapor(&r, &ctx).unwrap().confidence, confidence);
        r.language = Language::Rust;
        assert!(resolve_vapor(&r, &ctx).is_none());
    }
}
