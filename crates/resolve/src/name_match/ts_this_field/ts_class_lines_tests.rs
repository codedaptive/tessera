use super::ts_class_lines::ts_class_lines;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// Fork name-matcher.ts:30109-30115 slices the inclusive span and removes line and inline block comments.
#[test]
fn zut_class_span_and_line_comments() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.ts", "before\nclass A { // tail\n  x: /* inline */ T;\n}\nafter\n");
    let mut cls = node("a", NodeKind::Class, "A", "A", "a.ts", Language::Typescript, 2);
    cls.end_line = 4;
    assert_eq!(ts_class_lines(&cls, &ctx), vec!["class A { ", "  x:  T;", "}"]);
}
