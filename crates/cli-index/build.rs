// Build script: records the commit this binary was built from, for `version` (R-30, spec item 13).

use std::path::{Path, PathBuf};
use std::process::Command;

#[path = "build/watched_ref.rs"]
mod watched_ref;

/// The variable a release build outside git sets to name its commit.
const COMMIT_ENV: &str = "TESSERA_BUILD_COMMIT";

/// The trimmed output of `git <args>` run in `dir`, or None when git is missing, fails or prints nothing.
fn git(dir: &Path, args: &[&str]) -> Option<String> {
    Command::new("git")
        .args(args)
        .current_dir(dir)
        .output()
        .ok()
        .filter(|out| out.status.success())
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .map(|text| text.trim().to_string())
        .filter(|text| !text.is_empty())
}

/// The paths whose change means HEAD moved, for this checkout's worktree: its own HEAD (under `--git-dir`), and in
/// the shared dir (`--git-common-dir`) the packed refs and, for the branch HEAD names, its loose ref or, while the
/// branch has none (it is only in packed-refs), the nearest existing directory above it under `refs`. Cargo scans a
/// watched directory for any change, so the commit that creates the loose ref reruns the script. Only the paths
/// that exist: cargo reruns the script on every build for a path that does not.
fn head_files(dir: &Path) -> Vec<PathBuf> {
    // git prints both dirs relative to `dir` when they are below it.
    let resolve = |args: &[&str]| git(dir, args).map(|path| dir.join(path));
    let mut files = Vec::new();
    if let Some(git_dir) = resolve(&["rev-parse", "--git-dir"]) {
        files.push(git_dir.join("HEAD"));
    }
    if let Some(common) = resolve(&["rev-parse", "--git-common-dir"]) {
        files.push(common.join("packed-refs"));
        if let Some(branch) = git(dir, &["symbolic-ref", "-q", "HEAD"]) {
            files.extend(watched_ref::watched_ref(&common, &branch, &|path| path.exists()));
        }
    }
    files.into_iter().filter(|file| file.exists()).collect()
}

fn main() {
    let dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default());
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed={COMMIT_ENV}");
    for file in head_files(&dir) {
        println!("cargo:rerun-if-changed={}", file.display());
    }
    let commit = std::env::var(COMMIT_ENV)
        .ok()
        .filter(|commit| !commit.is_empty())
        .or_else(|| git(&dir, &["rev-parse", "--short=12", "HEAD"]))
        .unwrap_or_else(|| "unknown".to_string());
    println!("cargo:rustc-env={COMMIT_ENV}={commit}");
}
