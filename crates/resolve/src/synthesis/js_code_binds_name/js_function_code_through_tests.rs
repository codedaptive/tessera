use std::sync::Arc;

use super::js_function_code_through::js_function_code_through;
use ::resolve_base::test_support::node;
use ::shared::{Language, Node, NodeKind};

// 4fdda779 name-matcher.ts:13957-13975: the function's lines through `line`, or its last when it ends sooner,
// comments blanked; '' when `line` is before the function.

const SOURCE: &str = "a\nfunction f() { // c\n  x;\n}\nz";

fn lines(source: &str) -> Arc<[String]> {
    source.split('\n').map(str::to_string).collect()
}

fn function() -> Node {
    let mut func = node("f", NodeKind::Function, "f", "f", "src/app.js", Language::Javascript, 2);
    func.end_line = 4;
    func
}

fn through(all: &Arc<[String]>, line: u32) -> String {
    js_function_code_through(&function(), all, "src/app.js", line)
}

#[test]
fn first_line_only_with_its_comment_blanked() {
    assert_eq!(through(&lines(SOURCE), 2), "function f() {     ");
}

#[test]
fn through_a_middle_line() {
    assert_eq!(through(&lines(SOURCE), 3), "function f() {     \n  x;");
}

#[test]
fn line_past_the_function_stops_at_its_end() {
    assert_eq!(through(&lines(SOURCE), 9), "function f() {     \n  x;\n}");
}

#[test]
fn line_before_the_function_is_empty() {
    assert_eq!(through(&lines(SOURCE), 1), "");
}

#[test]
fn remembered_text_is_used_only_for_the_same_lines() {
    let first = lines(SOURCE);
    let changed = lines("a\nfunction g() { /* d */\n  y;\n}\nz");
    // (lines, line, expected): a repeat with the same allocation answers the same text; changed lines at the same
    // path, start and end answer their own text.
    let rows: [(&Arc<[String]>, u32, &str); 4] = [
        (&first, 3, "function f() {     \n  x;"),
        (&first, 3, "function f() {     \n  x;"),
        (&changed, 3, "function g() {        \n  y;"),
        (&first, 4, "function f() {     \n  x;\n}"),
    ];
    for (row, (all, line, expected)) in rows.into_iter().enumerate() {
        assert_eq!(through(all, line), expected, "row {row}");
    }
}
