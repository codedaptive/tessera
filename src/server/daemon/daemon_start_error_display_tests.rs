use super::DaemonStartError;

#[test]
fn says_who_holds_the_lock_or_what_failed() {
    assert_eq!(
        DaemonStartError::LockHeld { pid: Some(7) }.to_string(),
        "Another server (pid 7) already holds the lock."
    );
    assert_eq!(
        DaemonStartError::LockHeld { pid: None }.to_string(),
        "Another server (pid unknown) already holds the lock."
    );
    assert_eq!(
        DaemonStartError::Failed("no socket".into()).to_string(),
        "no socket"
    );
}
