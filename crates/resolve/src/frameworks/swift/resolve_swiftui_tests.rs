use super::resolve_swiftui::resolve_swiftui;
use ::resolve_base::context::MemoryContext;
use crate::frameworks::test_support::reference;
use crate::frameworks::test_support::target;
use ::shared::Language;
use ::shared::NodeKind;

#[test]
fn view_structs_precede_models_and_classes_take_the_model_fallback() {
    for (kind, confidence) in [(NodeKind::Struct, 0.85), (NodeKind::Class, 0.7)] {
        let mut ctx = MemoryContext::default();
        ctx.add_node(target("HomeView", kind, "App/Views/Home.swift"));
        let mut r = reference("HomeView");
        assert_eq!(resolve_swiftui(&r, &ctx).unwrap().confidence, confidence);
        r.language = Language::Objc;
        assert!(resolve_swiftui(&r, &ctx).is_none());
    }
}
