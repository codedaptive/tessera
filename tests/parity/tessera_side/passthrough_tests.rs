//! Unit 1 behaviour 6: `cli` runs the binary unmapped in <dir> (its exit and stdout are the verb's), `call` sends the
//! given tool name and JSON through botlink and unwraps the answer, `sync` runs `tessera sync` in <dir>.
use serde_json::json;

use super::{botlink_json, fake_calls, mcp_result, run_adapter, side_dir, side_env, side_path};

#[test]
fn cli_runs_the_binary_in_dir_unmapped() {
    let dir = side_dir("cli");
    let repo = side_path(&dir.path, "repo");
    dir.write("fake/reply", "raw out\n");
    dir.write("fake/code", "5");
    let run = run_adapter(
        &dir.path,
        &["cli", &repo, "node", "Foo", "-f", "a b"],
        &side_env(&dir.path),
    );
    assert_eq!((run.code, run.stdout.as_str()), (5, "raw out\n"), "{run:?}");
    let calls = fake_calls(&dir.path);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].args, ["node", "Foo", "-f", "a b"]);
    assert_eq!(calls[0].cwd, repo);
}

#[test]
fn call_sends_the_given_name_and_json_unwrapped() {
    let dir = side_dir("call");
    let repo = side_path(&dir.path, "repo");
    dir.write("fake/reply", &mcp_result("ready", false));
    let args = json!({"projectPath": repo}).to_string();
    let run = run_adapter(
        &dir.path,
        &["call", &repo, "codegraph_status", &args],
        &side_env(&dir.path),
    );
    assert_eq!((run.code, run.stdout.as_str()), (0, "ready\n"), "{run:?}");
    let calls = fake_calls(&dir.path);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].cwd, repo);
    assert_eq!(botlink_json(&calls[0], "codegraph_status"), json!({"projectPath": repo}));
}

#[test]
fn sync_runs_tessera_sync_in_dir() {
    let dir = side_dir("sync");
    let repo = side_path(&dir.path, "repo");
    let run = run_adapter(&dir.path, &["sync", &repo], &side_env(&dir.path));
    assert_eq!(run.code, 0, "{run:?}");
    let calls = fake_calls(&dir.path);
    assert_eq!(calls.len(), 1, "{calls:?}");
    assert_eq!(calls[0].args, ["sync"]);
    assert_eq!(calls[0].cwd, repo);
}
