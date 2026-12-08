//! Kit release checks through the Vcs seam and the builder's maintenance report.
//! The Unix process probe uses `libc::kill` with signal zero because std has no pid-existence probe.

use ::builder::check_kit_releases;
use ::repo_state::{GitVcs, Vcs};

use crate::support::{git, temp_tree};

/// A real origin's lightweight and annotated release tags are reported through the trait.
#[test]
fn kit_releases_vcs_lists_newer_tags_from_origin() {
    let tree = temp_tree("kit-release-tags");
    let origin = tree.root.join("origin.git");
    git(&tree.root, &["init", "--bare", origin.to_str().unwrap()]);
    git(&tree.root, &["clone", origin.to_str().unwrap(), "checkout"]);
    let checkout = tree.root.join("checkout");
    git(&checkout, &["commit", "--allow-empty", "-m", "initial"]);
    git(&checkout, &["tag", "v1.0.0"]);
    git(&checkout, &["tag", "v1.2.0"]);
    git(&checkout, &["tag", "-a", "v1.3.0", "-m", "release"]);
    git(&checkout, &["tag", "keep/x"]);
    git(&checkout, &["push", "origin", "HEAD", "--tags"]);

    let vcs = GitVcs::default();
    let vcs: &dyn Vcs = &vcs;
    let repos = format!("acme|v1.0.0|{}", checkout.display());
    assert_eq!(
        check_kit_releases(vcs, &repos),
        Ok("acme: newer than v1.0.0: v1.2.0, v1.3.0".into())
    );
}

/// A stopped remote lookup is recorded as a failed maintenance step and leaves no child process.
#[cfg(unix)]
#[test]
fn kit_releases_vcs_timeout_records_failure_and_stops_child() {
    use std::fs;
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    use ::builder::{MaintenanceReport, StepOutcome};
    use ::repo_state::CallControl;
    use serde_json::json;

    use crate::builder_service_support::in_process_with;
    use crate::support::write;

    let tree = temp_tree("kit-release-stop");
    let origin = tree.root.join("origin.git");
    git(&tree.root, &["init", "--bare", origin.to_str().unwrap()]);
    let checkout = tree.root.join("checkout");
    git(&tree.root, &["init", checkout.to_str().unwrap()]);
    git(&checkout, &["remote", "add", "origin", origin.to_str().unwrap()]);
    let pid_file = tree.root.join("sleep.pid");
    let upload_pack = tree.root.join("upload-pack.sh");
    write(&tree.root, "upload-pack.sh", &format!("sleep 30 &\necho $! > '{}'\nwait\n", pid_file.display()));
    git(&checkout, &["config", "remote.origin.uploadpack", &format!("/bin/sh '{}'", upload_pack.display())]);
    let repos = format!("acme|v1.0.0|{}", checkout.display());
    let (mut wire, _, serving) = in_process_with(&tree.root.join("state"), move |options| {
        options.kit_releases = Arc::new(move || {
            let vcs = GitVcs::default().under(CallControl::default().deadline(Duration::from_secs(1)));
            check_kit_releases(&vcs, &repos)
        });
    });
    let answer = wire.request("runMaintenance", json!({}));
    wire.close();
    serving.join().unwrap();
    assert_eq!(answer["ok"], true, "{answer}");
    let report: MaintenanceReport = serde_json::from_value(answer["result"].clone()).unwrap();
    let step = report.steps.iter().find(|step| step.step == "maintain-kit-release").unwrap();
    assert_eq!(step.outcome, StepOutcome::Failed("acme: git stopped before it answered".into()));

    let pid: libc::pid_t = fs::read_to_string(pid_file).unwrap().trim().parse().unwrap();
    assert!(pid > 1);
    let give_up = Instant::now() + Duration::from_secs(10);
    loop {
        // SAFETY: pid is a positive child pid; signal zero only probes its existence.
        let result = unsafe { libc::kill(pid, 0) };
        if result == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH) {
            break;
        }
        assert!(Instant::now() < give_up, "sleep child {pid} remains after the stopped call");
        std::thread::sleep(Duration::from_millis(20));
    }
}
