//! C1 with C2: a query the tessera side does not serve exits 4 with empty stdout and the last stderr line
//! `tessera: skipped: <reason>`, and no Tessera process is started for it (the fake's log stays empty).
use std::path::Path;

use super::{fake_calls, last_line, query_row, run_adapter, side_dir, side_env, side_path};

fn assert_skipped(root: &Path, args: &[&str], reason: &str) {
    let run = run_adapter(root, args, &side_env(root));
    assert_eq!(run.code, 4, "{args:?}: {run:?}");
    assert_eq!(run.stdout, "", "{args:?}: stdout");
    assert_eq!(last_line(&run.stderr), format!("tessera: skipped: {reason}"), "{args:?}");
    assert!(fake_calls(root).is_empty(), "{args:?}: Tessera was called");
}

fn assert_row_skipped(root: &Path, tool: &str, id: &str, reason: &str) {
    let repo = side_path(root, "repo");
    let row = query_row(tool, id);
    let mut args = vec!["query", repo.as_str(), tool];
    args.extend(row.iter().map(String::as_str));
    assert_skipped(root, &args, reason);
}

#[test]
fn zit_unserved_cli_only_rows_skip_without_a_call() {
    let dir = side_dir("skip-cli-only");
    for (tool, id) in [("cli-explore", "codex-memory-file"), ("context", "outbox-insert"),
        ("affected", "outbox-store-depth1"), ("implementations", "embedding-provider"), ("cycles", "repo")] {
        assert_row_skipped(&dir.path, tool, id, &format!("not served: {tool}"));
    }
}

#[test]
fn zit_orphans_base_is_served_with_a_botlink_call() {
    let dir = side_dir("served-orphans");
    let repo = side_path(&dir.path, "repo");
    dir.write("fake/reply", &super::mcp_result("an answer", false));
    let row = query_row("orphans", "base");
    let mut args = vec!["query", repo.as_str(), "orphans"];
    args.extend(row.iter().map(String::as_str));
    let run = run_adapter(&dir.path, &args, &side_env(&dir.path));
    assert_eq!(run.code, 0, "orphans/base: {run:?}");
    let calls = fake_calls(&dir.path);
    assert_eq!(calls.len(), 1, "orphans/base: {calls:?}");
    assert_eq!(super::botlink_json(&calls[0], "orphans"), serde_json::json!({
        "projectPath": repo, "base": "df3fc8295"
    }));
}

/// With no builder.log and no server.pid in the state dir, `jobs` and `open-dbs` answer empty with exit 0, read
/// from the state dir alone: no Tessera process is started.
#[test]
fn jobs_and_open_dbs_answer_empty_without_a_call() {
    let dir = side_dir("empty-verbs");
    for verb in ["jobs", "open-dbs"] {
        let run = run_adapter(&dir.path, &[verb], &side_env(&dir.path));
        assert_eq!((run.code, run.stdout.as_str()), (0, ""), "{verb}: {run:?}");
        assert!(fake_calls(&dir.path).is_empty(), "{verb}: Tessera was called");
    }
}
