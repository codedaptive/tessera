//! `code_graph_dir_name`: the `CODEGRAPH_DIR` override and what it refuses.

use std::ffi::OsStr;
use std::process::{Command, Output};

const CHILD: &str = "store::location::code_graph_dir_name_tests::public_environment_child";

fn environment_case(configured: Option<&OsStr>, expected: &str) -> Output {
    // Per-child environments keep these cases independent of every parallel test in the parent.
    let mut command = Command::new(std::env::current_exe().expect("test executable"));
    command
        .args(["--exact", CHILD, "--nocapture", "--test-threads=1"])
        .env("TESSERA_DIR_NAME_EXPECTED", expected)
        .env_remove("CODEGRAPH_DIR");
    if let Some(value) = configured {
        command.env("CODEGRAPH_DIR", value);
    }
    let output = command.output().expect("run and reap environment child");
    assert!(
        output.status.success(),
        "child failed: {}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("1 passed; 0 failed;"),
        "the exact child test did not run: {output:?}"
    );
    output
}

#[test]
fn public_environment_child() {
    let Ok(expected) = std::env::var("TESSERA_DIR_NAME_EXPECTED") else {
        return;
    };
    let dirname: fn() -> String = crate::store::location::code_graph_dir_name;
    assert_eq!(crate::store::location::DEFAULT_CODEGRAPH_DIR, ".codegraph");
    for _ in 0..2 {
        assert_eq!(dirname(), expected);
        assert_eq!(
            crate::store::location::database_path(std::path::Path::new("/projects/app")),
            std::path::Path::new("/projects/app")
                .join(&expected)
                .join("tessera.db")
        );
    }
}

#[test]
fn public_api_observes_each_childs_environment_without_leaking_state() {
    for (configured, expected) in [
        (None, ".codegraph"),
        (Some(""), ".codegraph"),
        (Some("   "), ".codegraph"),
        (Some(".first"), ".first"),
        (Some("  .second  "), ".second"),
    ] {
        let output = environment_case(configured.map(OsStr::new), expected);
        assert!(output.stderr.is_empty(), "unexpected warning: {output:?}");
    }
}

#[test]
fn public_api_and_database_path_share_one_invalid_value_warning() {
    for raw in [".", "..", "a/b", "a\\b", "/abs", "x..y"] {
        let output = environment_case(Some(OsStr::new(raw)), ".codegraph");
        assert_eq!(
            String::from_utf8(output.stderr).expect("warning UTF-8"),
            format!(
                "[codegraph] Ignoring invalid CODEGRAPH_DIR=\"{raw}\" — it must be a plain directory name (no path \
                 separators, no \"..\", not absolute). Using \".codegraph\".\n"
            )
        );
        assert!(!String::from_utf8_lossy(&output.stdout).contains("[codegraph]"));
    }
}

#[cfg(unix)]
#[test]
fn public_api_treats_a_non_utf8_environment_value_as_unset() {
    use std::os::unix::ffi::OsStrExt;
    let output = environment_case(Some(OsStr::from_bytes(b"\xff")), ".codegraph");
    assert!(output.stderr.is_empty());
}
