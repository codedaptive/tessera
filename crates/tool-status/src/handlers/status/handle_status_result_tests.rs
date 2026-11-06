use std::path::PathBuf;

use ::server_core::protocol::ToolResult;
use ::repo_state::WorktreeIndexMismatch;
use ::tool_support::handlers::tool_failure::tool_failure;

use super::change_counts::ChangeCounts;
use super::handle_status_result::handle_status_result;
use super::render_status::render_status;
use super::status_facts::StatusFacts;

#[test]
fn successful_facts_use_the_status_renderer() {
    let facts = StatusFacts {
        files: 4,
        nodes: 7,
        last_indexed_ms: Some(9_000),
        changes: Some(ChangeCounts {
            added: 2,
            modified: 1,
            removed: 3,
        }),
        ..StatusFacts::default()
    };
    let expected = ToolResult::text(render_status(&facts, None));
    assert_eq!(handle_status_result(Ok(facts), None), expected);
}

#[test]
fn successful_facts_forward_the_worktree_mismatch() {
    let facts = StatusFacts::default();
    let mismatch = WorktreeIndexMismatch {
        worktree_root: PathBuf::from("/repo/wt"),
        index_root: PathBuf::from("/repo/main"),
    };
    let expected = ToolResult::text(render_status(&facts, Some(&mismatch)));
    assert_eq!(handle_status_result(Ok(facts), Some(&mismatch)), expected);
}

#[test]
fn failed_facts_use_the_store_error_as_the_tool_failure() {
    let error = "index row: column indexed_at holds text, expected integer";
    let mismatch = WorktreeIndexMismatch {
        worktree_root: PathBuf::from("/repo/wt"),
        index_root: PathBuf::from("/repo/main"),
    };
    assert_eq!(
        handle_status_result(Err(error.into()), Some(&mismatch)),
        tool_failure(error)
    );
}
