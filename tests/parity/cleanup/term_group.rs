//! Sends the test's SIGTERM only while its creation-owned, unreaped leader still anchors the group identity.
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

use super::{guard_command, guard_registry_ready};

pub fn term_group(root: &Path, pgid: u32) {
    // This void API waits at most 20 s for teardown; expiry emits a diagnostic without signalling or panicking.
    let Ok(mut fixtures) = guard_registry_ready(root) else {
        return;
    };
    let fixture = fixtures
        .get_mut(root)
        .expect("the scenario has creation ownership");
    assert!(
        fixture.processes.iter().any(|process| {
            process.child.id() == pgid && process.expected == pgid && process.status.is_none()
        }),
        "SIGTERM requires an unreaped creation-owned group leader"
    );
    let status = guard_command(
        &mut fixture.commands,
        Command::new("/bin/sh").args(["-c", "kill -TERM -- \"-$1\"", "sh", &pgid.to_string()]),
        Instant::now() + Duration::from_secs(2),
    )
    .expect("the SIGTERM command ends");
    assert!(
        status.success(),
        "could not send SIGTERM to process group {pgid}"
    );
}
