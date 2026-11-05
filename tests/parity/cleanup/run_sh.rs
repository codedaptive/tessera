//! Runs a script with `sh` in a clean environment and captures what it printed and how it ended.
use std::path::Path;

use super::clean_command::clean_command;
use super::sh_run::ShRun;

pub fn run_sh(script: &Path, args: &[&str], env: &[(String, String)]) -> ShRun {
    let out = clean_command("sh", env)
        .arg(script)
        .args(args)
        .output()
        .expect("sh runs");
    ShRun {
        code: out.status.code().unwrap_or(-1),
        stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
    }
}
