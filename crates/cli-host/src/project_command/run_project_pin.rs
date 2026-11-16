//! `run_project_pin`: `project pin <path>` (fork `worktree-lifecycle/cli.ts:91-106` at `4fdda779`).

use ::builder::registry::{pin_project, register_project, registered_project_of, RegisterOptions};
use ::cli_support::index_commands::resolve_project_path;
use ::cli_support::Glyphs;
use ::shared::git::{git_common_dir, resolve_path};
use std::io::Write;
use std::path::Path;

/// Pins the index root `path` (resolved against `cwd`) belongs to, the root a tool call resolves to
/// (`resolve_project_path`): registers it, recording its git common dir (the one already recorded, else
/// `git_common_dir`'s, none outside git) so housekeeping can tell when a pinned worktree is removed, then sets its
/// pinned bit. Prints `Pinned <root>` on `out` and returns 0. A path that does not exist is `No such directory:
/// <path>` on `err` and 1, and the registry is not touched; a registry write that fails is its error on `err` and 1.
pub(crate) fn run_project_pin(
    state_dir: &Path,
    cwd: &Path,
    path: &str,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let colors = glyphs.colors;
    let absolute = resolve_path(cwd, Path::new(path));
    if !absolute.exists() {
        let _ = writeln!(err, "{} No such directory: {}", colors.paint(colors.red, glyphs.err), absolute.display());
        return 1;
    }
    let root = resolve_project_path(Some(path), cwd);
    let common_dir = registered_project_of(state_dir, &root)
        .and_then(|rec| rec.common_dir)
        .or_else(|| git_common_dir(&root).map(|dir| dir.to_string_lossy().into_owned()));
    let opts = RegisterOptions { common_dir, ..RegisterOptions::default() };
    match register_project(state_dir, &root, &opts).and_then(|_| pin_project(state_dir, &root)) {
        Ok(rec) => {
            let _ = writeln!(out, "{} Pinned {}", colors.paint(colors.green, glyphs.ok), rec.root);
            0
        }
        Err(why) => {
            let _ = writeln!(err, "{} {why}", colors.paint(colors.red, glyphs.err));
            1
        }
    }
}
