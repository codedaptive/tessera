//! Explore's failures are errors. A graph read that fails, a miss whose diagnostics read the graph and fail, and a
//! source file that has gone from disk after indexing are each an error answer, never a not-found answer.
use rusqlite::Connection;
use serde_json::json;
use ::store::location::database_path;

use super::indexed_repo::IndexedRepo;
use super::tool_explore_calls::focused_call;

const ALPHA: &str = "export function alphaFlow() { return 1; }\n";

fn set_alpha_kind(repo: &IndexedRepo, kind: &str) {
    let connection = Connection::open(database_path(repo.root())).unwrap();
    connection
        .execute(
            "UPDATE nodes SET kind = ?1 WHERE name = 'alphaFlow'",
            [kind],
        )
        .unwrap();
}

#[test]
fn rit_a_graph_read_that_fails_is_a_tool_failure_not_an_answer() {
    let repo = IndexedRepo::new("explore-graph-read", &[("src/a.ts", ALPHA)]);
    set_alpha_kind(&repo, "invalid_kind");
    let result = focused_call(&repo, &[], json!({"query":"alphaFlow"}));
    assert!(result.is_error, "{}", result.content[0].text);
    assert!(
        result.content[0].text.contains("Tool execution failed:"),
        "{}",
        result.content[0].text
    );
}

#[test]
fn rit_a_graph_failure_during_a_miss_is_an_error_not_no_relevant_code() {
    let repo = IndexedRepo::new("explore-graph-miss", &[("src/a.ts", ALPHA)]);
    set_alpha_kind(&repo, "invalid_kind");
    let result = focused_call(&repo, &[], json!({"query":"zzzzqqqq"}));
    assert!(result.is_error, "{}", result.content[0].text);
    assert!(
        result.content[0].text.contains("Tool execution failed:"),
        "{}",
        result.content[0].text
    );
}

#[test]
fn rit_a_source_file_gone_from_disk_after_indexing_is_an_error() {
    let repo = IndexedRepo::new("explore-gone", &[("src/a.ts", ALPHA)]);
    std::fs::remove_file(repo.root().join("src/a.ts")).unwrap();
    let result = focused_call(&repo, &[], json!({"query":"alphaFlow"}));
    assert!(result.is_error, "{}", result.content[0].text);
}
