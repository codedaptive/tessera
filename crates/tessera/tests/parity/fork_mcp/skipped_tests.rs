use super::fixture::{fork_fixture, query, rows};

#[test]
fn fork_mcp_skips_checkpoint_rows_without_starting_fork() {
    let dir = fork_fixture();
    let matching: Vec<_> = rows().into_iter().filter(|r| r[0] == "checkpoint").collect();
    assert_eq!(matching.len(), 3);
    for row in matching {
        let run = query(&dir.path, &row[0], &row[2..], false);
        assert_eq!(run.code, 4, "{}: {}{}", row[1], run.stdout, run.stderr);
        assert_eq!(run.stdout, "");
        assert_eq!(run.stderr.lines().last(), Some("fork: skipped: no MCP tool: checkpoint"));
        assert!(!dir.path.join("fork.log").exists());
    }
}

#[test]
fn fork_mcp_skips_json_cli_flags_without_starting_fork() {
    let dir = fork_fixture();
    let matching: Vec<_> = rows().into_iter().filter(|r| r[0] != "checkpoint" && r[2..].iter().any(|x| x == "-j")).collect();
    assert_eq!(matching.len(), 5);
    for row in matching {
        let run = query(&dir.path, &row[0], &row[2..], false);
        assert_eq!(run.code, 4, "{}/{}: {}{}", row[0], row[1], run.stdout, run.stderr);
        assert_eq!(run.stdout, "");
        assert_eq!(run.stderr.lines().last(), Some("fork: skipped: no MCP form: -j"));
        assert!(!dir.path.join("fork.log").exists());
    }
}

#[test]
fn fork_mcp_skips_unknown_tools_without_starting_fork() {
    let dir = fork_fixture();
    let run = query(&dir.path, "unknown", &[], false);
    assert_eq!(run.code, 4, "{}{}", run.stdout, run.stderr);
    assert_eq!(run.stdout, "");
    assert_eq!(run.stderr.lines().last(), Some("fork: skipped: no MCP tool: unknown"));
    assert!(!dir.path.join("fork.log").exists());
}
