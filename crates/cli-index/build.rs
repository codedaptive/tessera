// Build script: records the commit this binary was built from, for `version`. It reads version control only through
// ccvcslib (MISSION Done 9, docs/MISSION-tessera-2026-10-30.md:118; spec rule 19,
// docs/SPEC-codegraph-server-2026-10-30.md:85-86).

use std::path::PathBuf;

use ccvcslib::Vcs;

#[path = "build/build_commit.rs"]
mod build_commit;
#[path = "build/watch_paths.rs"]
mod watch_paths;
#[path = "build/watched_ref.rs"]
mod watched_ref;

/// The variable a release build outside git sets to name its commit.
const COMMIT_ENV: &str = "TESSERA_BUILD_COMMIT";

fn main() {
    let dir = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap_or_default());
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed={COMMIT_ENV}");
    let vcs = ccvcslib::GitVcs::default();
    let checked = vcs.checked_out(&dir).ok();
    let branch = checked.as_ref().and_then(|checked| checked.branch.clone());
    // checked_out fails when HEAD names a ref outside refs/heads/: the commit is still read through revision, but that
    // ref is not watched (no branch), until ccvcslib answers which files to watch for HEAD.
    let head = checked.and_then(|checked| checked.revision).or_else(|| vcs.revision(&dir).ok());
    let watched = watch_paths::watch_paths(
        vcs.own_store(&dir).ok().as_deref(),
        vcs.shared_store(&dir).ok().as_deref(),
        branch.as_deref(),
        &|path| path.exists(),
    );
    for file in watched {
        println!("cargo:rerun-if-changed={}", file.display());
    }
    let commit = build_commit::build_commit(
        std::env::var(COMMIT_ENV).ok().as_deref(),
        head.as_ref().map(|head| head.0.as_str()),
    );
    println!("cargo:rustc-env={COMMIT_ENV}={commit}");
}
