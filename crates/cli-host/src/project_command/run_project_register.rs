//! `run_project_register`: `project register <folder> --base <base> [--kind overlay|index]` (spec rule 11).

use super::project_common_dir::project_common_dir;
use ::builder::registry::{register_project, ProjectKind, RegisterOptions};
use ::cli_support::Glyphs;
use ::shared::git::{canonical_path, resolve_path};
use std::io::Write;
use std::path::Path;

/// Registers `folder` itself (resolved against `cwd`; not walked up to an index root) as a `kind` layer over `base`
/// (resolved against `cwd`, recorded by its canonical path), recording its git common dir (`project_common_dir`)
/// as `project pin` does, and never pins it. Prints `Registered <root> over
/// <base>` on `out` and returns 0. A folder or base that does not exist is `No such directory: <path>` on `err` and
/// 1, and the registry is not touched; a registration the registry refuses (another base or kind already recorded)
/// or fails to write is its error on `err` and 1.
#[allow(clippy::too_many_arguments)] // the leaf's three arguments beside the shared state dir, cwd, glyphs and streams.
pub(crate) fn run_project_register(
    state_dir: &Path,
    cwd: &Path,
    folder: &str,
    base: &str,
    kind: ProjectKind,
    glyphs: &Glyphs,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    let colors = glyphs.colors;
    let folder = resolve_path(cwd, Path::new(folder));
    let base = resolve_path(cwd, Path::new(base));
    if let Some(missing) = [&folder, &base].into_iter().find(|path| !path.exists()) {
        let _ = writeln!(err, "{} No such directory: {}", colors.paint(colors.red, glyphs.err), missing.display());
        return 1;
    }
    let base = canonical_path(&base).to_string_lossy().into_owned();
    let opts = RegisterOptions {
        common_dir: project_common_dir(state_dir, &folder),
        kind: Some(kind),
        base: Some(base.clone()),
        ..RegisterOptions::default()
    };
    match register_project(state_dir, &folder, &opts) {
        Ok(rec) => {
            let _ = writeln!(out, "{} Registered {} over {base}", colors.paint(colors.green, glyphs.ok), rec.root);
            0
        }
        Err(why) => {
            let _ = writeln!(err, "{} {why}", colors.paint(colors.red, glyphs.err));
            1
        }
    }
}
