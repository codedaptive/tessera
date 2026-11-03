//! Whether a held lookup's Node script installed under `root` still runs. Free lookups exec `/bin/ps` without naming
//! this script, so this helper does not detect those processes.
use std::path::Path;
use std::process::Command;

pub fn ps_shim_running(root: &Path) -> bool {
    let script = root.join("shim/ps_shim.mjs").display().to_string();
    Command::new("pgrep")
        .args(["-f", script.as_str()])
        .status()
        .expect("pgrep runs")
        .success()
}
