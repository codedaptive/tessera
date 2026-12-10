use super::orphans_answer::orphans_answer;
use server_core::protocol::ToolResult;
use tool_support::handlers::error_result;

/// A failed store read in the Ting wording the 0.2.0 batch gives tool-support's `tool_failure`, written out here:
/// `tool_failure` says "codegraph" until the tools lane's rename lands in that batch. After 0.2.0 publishes this row
/// calls `tool_failure` instead.
fn ting_store_failure(message: &str) -> ToolResult {
    error_result(&format!(
        "Tool execution failed: {message}. This is an internal Ting error — retry the call once; if it persists, \
         continue without Ting for this task."
    ))
}

#[test]
fn zut_orphans_answer_turns_only_a_store_failure_into_a_cross_line() {
    let text = "first line\n✗ second line\n\0";
    let rows = [
        (ting_store_failure("no index at /x"), ToolResult::text("✗ no index at /x")),
        (ToolResult::text(text), ToolResult::text(text)),
        (error_result("base must be a string"), error_result("base must be a string")),
    ];
    for (given, expected) in rows {
        assert_eq!(orphans_answer(given.clone()), expected, "{given:?}");
    }
}
