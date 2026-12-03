//! `clean_up_seed_files`: remove what a failed seed wrote into the target, and only that.

use std::path::Path;

use super::remove_staged::remove_staged;
use super::seed_files::SeedFiles;
use super::side_file::side_file;
use super::{cleanup_plan, still_own, OwnFile};

/// The fork's `removeOwnFiles` (seed.ts:694-702): the staged copy, its side files and its staged sidecar copies
/// always go; the WAL and the `.gitignore` as `cleanup_plan` decides, `locked` saying whether this seed holds the
/// target's writer lock. The sidecar files this seed installed go only while no database is at the target path,
/// as the WAL: a database there was installed by another process, which relies on the sidecar beside it.
pub(super) fn clean_up_seed_files(files: &mut SeedFiles, locked: bool) {
    files.cleaned = true;
    remove_staged(&files.staged);
    let wal = side_file(&files.db, "-wal");
    let gitignore = files.dir.join(".gitignore");
    let database_present = files.db.exists();
    let plan = cleanup_plan(
        database_present,
        locked,
        owned(files.wal.as_ref(), &wal),
        owned(files.gitignore.as_ref(), &gitignore),
    );
    if plan.remove_wal {
        let _ = std::fs::remove_file(wal);
    }
    if plan.remove_gitignore {
        let _ = std::fs::remove_file(gitignore);
    }
    if !database_present {
        for installed in files.installed_search.drain(..) {
            let _ = std::fs::remove_file(installed);
        }
    }
}

/// Whether the file at `path` is still the one this seed wrote (`written`; None when it wrote none).
fn owned(written: Option<&OwnFile>, path: &Path) -> bool {
    written.is_some_and(|written| still_own(written, OwnFile::read(path).as_ref()))
}
