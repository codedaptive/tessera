use super::with_command_supervision;
use ::cli_support::ServeEnv;
use std::path::Path;
#[cfg(unix)]
use std::time::{Duration, Instant};

/// The children's watchdog deadline. Each activity loop waits `PULSE` before pulsing or writing; the longer
/// deadline leaves scheduler slack. Storage activity refreshes liveness when the watcher observes a changed stamp.
#[cfg(unix)]
const DEADLINE_MS: u64 = 1000;
#[cfg(unix)]
const PULSE: Duration = Duration::from_millis(20);
/// Progress and storage each keep working for twice the deadline, so a watchdog that ignored them would fire inside it.
#[cfg(unix)]
const SPAN: Duration = Duration::from_millis(2 * DEADLINE_MS);
/// Wait before the wedged child's sentinel exit 77. The watchdog checks every fifth of the deadline and should
/// kill at the first poll past the idle deadline; this longer wait detects a watchdog that fails to kill.
#[cfg(unix)]
const WEDGE_SENTINEL: Duration = Duration::from_secs(5);

/// Real child processes and a real 1 s watchdog clock: the zone group, not the unit group (rule 11).
#[cfg(unix)]
mod integration {
    use super::*;

    #[test]
    fn command_watchdog_child() {
        let Ok(case) = std::env::var("TESSERA_TEST_COMMAND_WATCH") else { return; };
        let parent = ::server_host::proxy::current_parent_pid();
        let env = ServeEnv { parent_pid: parent,
            host_ppid: (case == "parent").then(|| ::shared::test_pids::dead_pid().to_string()),
            ppid_poll: Some(if case == "parent" { "10" } else { "0" }.into()),
            no_watchdog: (case == "parent").then(|| "1".into()), watchdog_timeout: Some(DEADLINE_MS.to_string()),
            ..ServeEnv::default() };
        let db = std::env::var_os("TESSERA_TEST_COMMAND_DB").map(std::path::PathBuf::from)
            .unwrap_or_else(|| "/no-progress-db".into());
        let result = with_command_supervision("index", &env, &db, |pulse| {
            let (_tx, rx) = std::sync::mpsc::channel::<()>();
            if case == "progress" || case == "storage" {
                let started = Instant::now();
                let mut written = 0;
                while started.elapsed() < SPAN {
                    let _ = rx.recv_timeout(PULSE);
                    if case == "progress" { pulse(); }
                    else { written += 1; std::fs::write(&db, "x".repeat(written)).unwrap(); }
                }
                return Ok(());
            }
            let _ = rx.recv_timeout(WEDGE_SENTINEL);
            std::process::exit(77);
        });
        assert!(result.is_ok());
    }

    // slow: the progress and storage children must each outlive the 1 s watchdog deadline (2 s of real pulses or
    // database writes), and the wedged child waits for its kill one deadline after its last stamp.
    #[test]
    fn parent_loss_aborts_with_one_true_wedges_are_killed_and_progress_survives() {
        use std::os::unix::process::ExitStatusExt;
        for case in ["parent", "wedge", "progress", "storage"] {
            let tmp = ::shared::test_support::TempDir::new("command-watch-progress");
            let r = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "index_commands::with_command_supervision_tests::integration::command_watchdog_child",
                    "--nocapture"])
                .env("TESSERA_TEST_COMMAND_WATCH", case).env("TESSERA_TEST_COMMAND_DB", tmp.join("data")).output().unwrap();
            let stderr = String::from_utf8_lossy(&r.stderr);
            match case {
                "parent" => { assert_eq!(r.status.code(), Some(1), "parent: {:?}\n{stderr}", r.status);
                    assert!(stderr.contains("[CodeGraph index] Parent process exited"), "parent: {stderr}"); },
                "wedge" => assert_eq!(r.status.signal(), Some(9), "wedge: {:?}\n{stderr}", r.status),
                _ => assert!(r.status.success(), "{case}: {:?}\n{stderr}", r.status),
            }
        }
    }
}

#[test]
fn active_watches_stop_on_work_errors_and_unwinding() {
    let env = ServeEnv { watchdog_timeout: Some("10000".into()), ppid_poll: Some("0".into()), ..ServeEnv::default() };
    assert_eq!(with_command_supervision("index", &env, Path::new("/not-a-db"), |_| -> Result<(), String> {
        Err("index failed".into())
    }).unwrap_err(), "index failed");
    assert!(std::panic::catch_unwind(|| {
        let _ = with_command_supervision("index", &env, Path::new("/not-a-db"), |_| -> Result<(), String> {
            panic!("index unwound");
        });
    }).is_err());
}

#[test]
fn disabled_watches_return_the_work_result_without_leaving_threads() {
    let env = ServeEnv { no_watchdog: Some("1".into()), ppid_poll: Some("0".into()), ..ServeEnv::default() };
    assert_eq!(with_command_supervision("index", &env, Path::new("/not-a-db"), |progress| {
        progress(); Ok(7)
    }).unwrap(), 7);
    assert_eq!(with_command_supervision("init", &env, Path::new("/not-a-db"), |_| -> Result<(), String> {
        Err("index failed".into())
    }).unwrap_err(), "index failed");
}
