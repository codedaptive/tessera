//! Uses an unsafe libc call to raise a signal in an isolated child.
#![cfg(unix)]

/// These tests use child processes and process-wide signal handlers, so they are integration tests (rule 11).
mod integration {
    use super::super::{arm_stop_signal, wait_for_stop_signal};
    use std::io::Write;
    use std::time::{Duration, Instant};

    /// Printed by the child once it has survived the SIGTERM raised after arming.
    const MARKER: &str = "arm-stop-signal child: survived SIGTERM";

    /// Set for the child process: arming installs process-wide signal handlers, so the test runs it in a child
    /// rather than in the parent process shared by the tests.
    const CHILD: &str = "TESSERA_ARM_STOP_SIGNAL_CHILD";

    /// Runs one test of this binary in a child with `CHILD` set, returning its status and output. A copy of the
    /// runner in `wait_for_stop_signal_tests.rs`: test files share no private helpers.
    fn run_child(test: &str) -> (std::process::ExitStatus, String) {
        let mut child = std::process::Command::new(std::env::current_exe().unwrap())
            .args(["--exact", test, "--test-threads=1"])
            .env(CHILD, "1")
            .stdout(std::process::Stdio::piped())
            .stderr(std::process::Stdio::piped())
            .spawn()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(60);
        while child.try_wait().unwrap().is_none() {
            if Instant::now() >= deadline {
                child.kill().unwrap();
                child.wait().unwrap();
                panic!("child test {test} did not terminate");
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        let output = child.wait_with_output().unwrap();
        let mut out = String::from_utf8_lossy(&output.stdout).into_owned();
        out.push_str(&String::from_utf8_lossy(&output.stderr));
        (output.status, out)
    }

    #[test]
    fn a_sigterm_after_arming_is_recorded_and_returned_by_the_next_wait() {
        if std::env::var(CHILD).is_ok() {
            arm_stop_signal();
            // SAFETY: this signal is intentionally directed at the child, with no wait running.
            unsafe { libc::raise(libc::SIGTERM) };
            let mut stdout = std::io::stdout().lock();
            writeln!(stdout, "{MARKER}").unwrap();
            stdout.flush().unwrap();
            drop(stdout);
            assert_eq!(wait_for_stop_signal(&|| None), "SIGTERM");
            return;
        }
        let (status, out) = run_child(
            "daemon::arm_stop_signal_tests::integration::a_sigterm_after_arming_is_recorded_and_returned_by_the_next_wait",
        );
        assert!(out.contains(MARKER), "child died at the SIGTERM: {out}");
        assert!(status.success(), "{out}");
        assert!(out.contains("1 passed"), "{out}");
    }
}
