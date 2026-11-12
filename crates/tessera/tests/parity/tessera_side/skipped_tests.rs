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
fn unserved_tools_skip_without_a_call() {
    let dir = side_dir("skip-tools");
    for (tool, id) in [
        ("explore", "codex-memory-file"),
        ("grep", "codex-memory-store"),
        ("blast", "base"),
        ("orphans", "base"),
        ("suspects", "top10"),
        ("checkpoint", "plain"),
    ] {
        assert_row_skipped(&dir.path, tool, id, &format!("not served: {tool}"));
    }
}

#[test]
fn fresh_rows_skip_without_a_call() {
    let dir = side_dir("skip-fresh");
    for (tool, id) in [
        ("node", "codex-memory-store.fresh"),
        ("search", "memory-store.fresh"),
        ("callers", "insert-entry.fresh"),
        ("callees", "dispatch.fresh"),
        ("impact", "codex-memory-store.fresh"),
    ] {
        assert_row_skipped(&dir.path, tool, id, "not served: --fresh");
    }
}

#[test]
fn json_flag_rows_skip_without_a_call() {
    let dir = side_dir("skip-json");
    for (tool, id) in [
        ("search", "memory-store-json"),
        ("callers", "insert-entry-json"),
        ("impact", "codex-memory-store-json"),
        ("files", "queuekit-json"),
        ("status", "json"),
    ] {
        assert_row_skipped(&dir.path, tool, id, "no MCP form: -j");
    }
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
