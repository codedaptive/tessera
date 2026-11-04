//! Process isolation for the explore dedup opt-in. The builder reads `CODEGRAPH_EXPLORE_DEDUP` on every call, and the
//! environment is shared by every test thread, so a test that needs a setting runs in a child process: this test binary,
//! re-run with `--exact` on that one test and `--test-threads=1`, with the variable set on the child's `Command` only.
//! The parent never writes its own environment. Inside the child, `set_dedup` may write it, because the child has no
//! other test running beside it.
use std::ffi::OsStr;
use std::process::{Command, Stdio};

/// The host opt-in the builder reads on every call.
pub const DEDUP_ENV: &str = "CODEGRAPH_EXPLORE_DEDUP";

/// Set for the child: the full name of the one test it must run.
const CHILD_MARKER: &str = "CODEGRAPH_TOOLS_TEST_CHILD";

/// In the parent, starts the child for `test` (its full name as libtest prints it) with `DEDUP_ENV` set to `dedup` on the
/// child (absent for None), waits for it to pass, then returns true so the caller skips its test body. In the child for
/// `test` it returns false, and the test body runs in-process.
pub fn handed_to_child(test: &str, dedup: Option<&OsStr>) -> bool {
    match std::env::var(CHILD_MARKER) {
        Ok(name) => {
            assert_eq!(name, test, "the child started for {name} was asked to run {test}");
            false
        }
        Err(_) => {
            start_child(test, dedup);
            true
        }
    }
}

/// `handed_to_child` with the host opt-in set to `1`: the existing dedup consumers run opted in.
pub fn opted_in(test: &str) -> bool {
    handed_to_child(test, Some(OsStr::new("1")))
}

/// Sets or removes `DEDUP_ENV` for the calls that follow. Only a child may write it, so the parent's environment never
/// changes.
pub fn set_dedup(value: Option<&str>) {
    assert!(std::env::var_os(CHILD_MARKER).is_some(), "the environment is written only in a child process");
    match value {
        Some(value) => std::env::set_var(DEDUP_ENV, value),
        None => std::env::remove_var(DEDUP_ENV),
    }
}

/// Runs `test` as the only test of a child process and passes only when the child exits 0 and reports one test run and
/// passed, so a misspelt name (zero tests run) cannot pass as green.
fn start_child(test: &str, dedup: Option<&OsStr>) {
    let mut command = Command::new(std::env::current_exe().expect("the test binary"));
    command
        .args(["--exact", test, "--test-threads=1"])
        .env(CHILD_MARKER, test)
        .env_remove(DEDUP_ENV)
        .stdin(Stdio::null());
    if let Some(value) = dedup {
        command.env(DEDUP_ENV, value);
    }
    let output = command.output().expect("the child runs");
    let report = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(output.status.success(), "{test} failed in its child:\n{report}");
    assert!(report.contains("running 1 test\n"), "the child did not run exactly one test:\n{report}");
    assert!(report.contains("test result: ok. 1 passed;"), "{test} did not pass in its child:\n{report}");
}
