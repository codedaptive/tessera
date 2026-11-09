use super::wait_for_stop_signal;

/// Set for the child the test below spawns: the wait installs process-wide signal handlers, so it runs only in
/// a child, never in this process, which every test shares.
const CHILD: &str = "TESSERA_STOP_SIGNAL_CHILD";

#[test]
fn child_returns_the_signal_it_receives() {
    if std::env::var(CHILD).is_err() {
        return;
    }
    let raiser = std::thread::spawn(|| {
        std::thread::sleep(std::time::Duration::from_millis(100));
        // SAFETY: raising SIGTERM at this process, whose handler the wait has installed.
        unsafe { libc::raise(libc::SIGTERM) };
    });
    assert_eq!(wait_for_stop_signal(&|| None), "SIGTERM");
    raiser.join().unwrap();
}

#[test]
fn child_returns_the_requested_stop() {
    if std::env::var(CHILD).is_err() {
        return;
    }
    assert_eq!(wait_for_stop_signal(&|| Some("install changed")), "install changed");
}

#[test]
fn requested_stop_ends_the_wait_without_a_signal() {
    let mut child = std::process::Command::new(std::env::current_exe().expect("test binary"))
        .args([
            "--exact",
            "daemon::wait_for_stop_signal_tests::child_returns_the_requested_stop",
            "--test-threads=1",
        ])
        .env(CHILD, "1")
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("child runs");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(3);
    while child.try_wait().unwrap().is_none() {
        if std::time::Instant::now() >= deadline {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("requested stop did not return");
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    let out = child.wait_with_output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success(), "{stdout}{}", String::from_utf8_lossy(&out.stderr));
    assert!(stdout.contains("1 passed"), "{stdout}");
}

#[test]
fn sigterm_ends_the_wait_instead_of_the_process() {
    let out = std::process::Command::new(std::env::current_exe().expect("test binary"))
        .args([
            "--exact",
            "daemon::wait_for_stop_signal_tests::child_returns_the_signal_it_receives",
            "--test-threads=1",
        ])
        .env(CHILD, "1")
        .output()
        .expect("child runs");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        out.status.success(),
        "{stdout}{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(stdout.contains("1 passed"), "{stdout}");
}
