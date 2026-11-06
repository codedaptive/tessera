use super::one_owners_method::one_owners_method;
use crate::resolve::{context::MemoryContext, frameworks::test_support::target};
use crate::shared::NodeKind;

#[test]
fn request_overload_precedes_earlier_overloads_and_different_owners_are_ambiguous() {
    let mut ctx = MemoryContext::default();
    ctx.add_file(
        "App/Handlers.swift",
        "func show(value: String) {}\n\n\nfunc show(req: Request) {}\n",
    );
    let mut first = target("show", NodeKind::Method, "App/Handlers.swift");
    first.id = "first".into();
    first.qualified_name = "Owner::show".into();
    first.end_line = 1;
    let mut request = first.clone();
    request.id = "request".into();
    request.start_line = 4;
    request.end_line = 4;
    let owner =
        |node: &crate::shared::Node| node.qualified_name.rsplit_once("::").unwrap().0.to_string();
    assert_eq!(
        one_owners_method(&[first.clone(), request.clone()], owner, &ctx),
        Some("request".into())
    );
    request.qualified_name = "Other::show".into();
    assert_eq!(one_owners_method(&[first, request], owner, &ctx), None);
}
