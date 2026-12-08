use crate::done::completeness::{judge_reasons, read_done_answer};

const MCP_TEXT: &str = "call\timpact/q.mcp-text\tcodegraph_impact\t{}";
const CUT_MCP: &str = "call\tcallers/cut-short.mcp-text\tcodegraph_callers\t{}";
const CLI_JSON: &str = "cli\tcallers/q.cli-json\tcallers\tq\t-j";
const WORDS: &str = "tools crates/tool-support/src/completeness/reason_details.rs:15";
const KIND: &str = "tools crates/tool-support/src/completeness/reason_kind.rs:27";

fn json(complete: bool, reasons: &str, truncated: bool) -> String {
    format!("{{\"truncated\": {truncated}, \"completeness\": {{\"complete\": {complete}, \"reasons\": [{reasons}]}}}}\n--- exit 0 ---\n")
}

#[test]
fn zut_judge_reasons() {
    let unresolved = r#"{"kind": "unresolved", "detail": "3 unresolved references named parse"}"#;
    let cut = r#"{"kind": "cut-short", "detail": "cut short by the limit of 5"}"#;
    for (case, row, text, expected) in [
        ("text: rule 45's example and a limit", MCP_TEXT, "a\n\nMay be missing edges: 3 unresolved references named parse; cut short by depth 2\n--- exit 0 ---\n".to_string(), Some((None, Some(3), WORDS))),
        ("text: complete", MCP_TEXT, "a\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((None, Some(3), WORDS))),
        ("text: words of no reason", MCP_TEXT, "May be missing edges: some callers may hide\n--- exit 0 ---\n".to_string(), Some((Some("`some callers may hide` is no rule 46 reason with what it applies to"), Some(1), WORDS))),
        ("text: not-indexed with no count", MCP_TEXT, "May be missing edges: files failed to parse\n--- exit 0 ---\n".to_string(), Some((Some("`files failed to parse` is no rule 46 reason with what it applies to"), Some(1), WORDS))),
        ("text: no completeness, not cut", MCP_TEXT, "a\n--- exit 0 ---\n".to_string(), None),
        ("text: the cut-short form names its limit", CUT_MCP, "a\n\nMay be missing edges: cut short by the limit of 1\n--- exit 0 ---\n".to_string(), Some((None, Some(3), WORDS))),
        ("text: the cut-short form says complete", CUT_MCP, "a\n\nComplete.\n--- exit 0 ---\n".to_string(), Some((Some("cut short, but no cut-short reason"), Some(3), "tools crates/tool-support/src/handlers/symbols/neighbour_parts.rs:80"))),
        ("text: the cut-short form gives none", CUT_MCP, "a\n--- exit 0 ---\n".to_string(), Some((Some("cut short, but no cut-short reason"), None, "tools crates/tool-support/src/handlers/symbols/neighbour_parts.rs:80"))),
        ("JSON: kinds match their words", CLI_JSON, json(false, &format!("{unresolved}, {cut}"), true), Some((None, None, WORDS))),
        ("JSON: a kind outside the list", CLI_JSON, json(false, r#"{"kind": "missing", "detail": "3 unresolved references named parse"}"#, false), Some((Some("reason missing: `3 unresolved references named parse` is not its kind's words"), None, KIND))),
        ("JSON: a kind with another kind's words", CLI_JSON, json(false, r#"{"kind": "stale", "detail": "3 unresolved references named parse"}"#, false), Some((Some("reason stale: `3 unresolved references named parse` is not its kind's words"), None, KIND))),
        ("JSON: truncated with no cut-short", CLI_JSON, json(true, "", true), Some((Some("cut short, but no cut-short reason"), None, "server crates/cli-nav/src/nav_commands/graph/callers_answer.rs:97"))),
        ("JSON: not truncated, complete", CLI_JSON, json(true, "", false), Some((None, None, WORDS))),
    ] {
        let answer = read_done_answer(row, &text).unwrap();
        let id = row.split('\t').nth(1).unwrap();
        let got = judge_reasons(&answer).map(|v| {
            assert_eq!((v.rule, v.answer.as_str()), (46, id), "{case}");
            (v.failure, v.line, v.owner)
        });
        let expected = expected.map(|(failure, line, owner)| (failure.map(str::to_string), line, owner.to_string()));
        assert_eq!(got, expected, "{case}");
    }
}
