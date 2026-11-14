use super::js_function_code_through::js_function_code_through;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::node;
use ::shared::{Language, NodeKind};

// 4fdda779 name-matcher.ts:13957-13975: the function's lines through `line`, or its last when it ends sooner,
// comments blanked; '' when `line` is before the function.

const SOURCE: &str = "a\nfunction f() { // c\n  x;\n}\nz";

fn through(line: u32) -> String {
    let mut ctx = MemoryContext::default();
    ctx.add_file("src/app.js", SOURCE);
    let mut func = node("f", NodeKind::Function, "f", "f", "src/app.js", Language::Javascript, 2);
    func.end_line = 4;
    js_function_code_through(&func, "src/app.js", line, &ctx)
}

#[test]
fn first_line_only_with_its_comment_blanked() {
    assert_eq!(through(2), "function f() {     ");
}

#[test]
fn through_a_middle_line() {
    assert_eq!(through(3), "function f() {     \n  x;");
}

#[test]
fn line_past_the_function_stops_at_its_end() {
    assert_eq!(through(9), "function f() {     \n  x;\n}");
}

#[test]
fn line_before_the_function_is_empty() {
    assert_eq!(through(1), "");
}
