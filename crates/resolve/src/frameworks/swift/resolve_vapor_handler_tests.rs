use super::resolve_vapor_handler::resolve_vapor_handler;
use ::resolve_base::context::MemoryContext;
use crate::frameworks::test_support::reference;
use crate::frameworks::test_support::target;
use ::shared::NodeKind;

#[test]
fn named_owners_never_fall_back_to_unrelated_methods() {
    let mut ctx = MemoryContext::default();
    let mut first = target("show", NodeKind::Method, "App/One.swift");
    first.qualified_name = "One::show".into();
    ctx.add_node(first.clone());
    let mut second = target("show", NodeKind::Method, "App/Two.swift");
    second.qualified_name = "Two::show".into();
    ctx.add_node(second);
    let r = reference("One@show");
    assert_eq!(
        resolve_vapor_handler(Some("One"), "show", &r, &ctx),
        Some(first.id)
    );
    assert_eq!(
        resolve_vapor_handler(Some("Missing"), "show", &r, &ctx),
        None
    );
    assert_eq!(resolve_vapor_handler(None, "show", &r, &ctx), None);
}

#[test]
fn bare_top_level_handler_is_unique_across_files_or_prefers_its_own_file() {
    let mut ctx = MemoryContext::default();
    let first = target("hello", NodeKind::Function, "App/One.swift");
    ctx.add_node(first.clone());
    let mut r = reference("@hello");
    assert_eq!(
        resolve_vapor_handler(None, "hello", &r, &ctx),
        Some(first.id)
    );
    let own = target("hello", NodeKind::Function, "App/Caller.swift");
    ctx.add_node(own.clone());
    assert_eq!(resolve_vapor_handler(None, "hello", &r, &ctx), Some(own.id));
    r.file_path = "Elsewhere.swift".into();
    assert_eq!(resolve_vapor_handler(None, "hello", &r, &ctx), None);
}
