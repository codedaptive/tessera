use super::ts_field_declaration::ts_field_declaration;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::import_resolver::JsImportResolver;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};
use std::collections::HashSet;

fn declaration(source: &str, field: &str) -> Option<String> {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.ts", source);
    let mut cls = node("a", NodeKind::Class, "Service", "Service", "a.ts", Language::Typescript, 1);
    cls.end_line = 8;
    let r = uref("Service::run", "this.next.go", EdgeKind::Calls.into(), "a.ts", Language::Typescript, 2);
    let line = ts_field_declaration(&cls, field, &r, &ctx, &JsImportResolver::new(), &mut HashSet::new())?;
    (!line.value_type && !line.injector).then_some(line.type_name)
}

// Fork name-matcher.ts:30312-30357,30371-30383; probe c2a.
#[test] fn zut_typed_field_declaration() {
    assert_eq!(declaration("class Service {\n next: Service;\n register() { this.next.register(); }\n}\n", "next").as_deref(), Some("Service"));
}
// Fork :30312-30357,30371-30383; probe c3.
#[test] fn zut_constructed_field_declaration() {
    assert_eq!(declaration("class Service {\n constructor() {\n this.child = new Service();\n }\n}\n", "child").as_deref(), Some("Service"));
}
// Fork :30312-30357 picks the first matching line.
#[test] fn zut_first_matching_line_wins() {
    assert_eq!(declaration("class Service {\n next: First;\n next: Second;\n}\n", "next").as_deref(), Some("First"));
}
// Fork :30276-30279,30371-30383; the port declines unsupported value types.
#[test] fn zut_unhandled_stops_before_later_type() {
    assert_eq!(declaration("class Service {\n next: typeof DraftHub;\n next: Service;\n}\n", "next"), None);
}
// Fork :30109-30115,30221-30237 scans strings as source; a string is not a field declaration.
#[test]
#[ignore = "fork treats the string literal as a field declaration"]
fn zut_string_literal_is_not_a_field_declaration() {
    assert_eq!(declaration("class Service {\n label = 'next: Other';\n next: Service;\n}\n", "next").as_deref(), Some("Service"));
}
// Fork :30312-30357 finds no absent field.
#[test] fn zut_absent_field_has_no_declaration() {
    assert_eq!(declaration("class Service {\n other: Service;\n}\n", "next"), None);
}
