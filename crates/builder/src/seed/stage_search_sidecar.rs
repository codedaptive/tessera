//! `stage_search_sidecar`: copy the source's search sidecar beside the staged database, under the same fence.

use std::path::{Path, PathBuf};

use ::search::search::corpus::search_sidecar_path;

use super::clone_or_copy::clone_or_copy;
use super::fenced_snapshot::wal_len;
use super::side_file::side_file;
use super::wal_verdict;

/// Copy each file of the search sidecar beside `source_db` (every `.db` in its folder whose name starts with the
/// sidecar's stem: `search_sidecar_path`'s file, its delta and its base generations) to `<staged>-search<rest>`,
/// where the source is named `<stem><rest>`, and return each copy with the file name it is installed under. Called
/// inside the fence right after the database's copy, so the sidecar is the same snapshot.
///
/// All or nothing: a file whose `-wal` is not absent or empty before and after its copy (`wal_verdict`), or whose
/// copy fails, may be torn, so every copy staged so far is removed and nothing is returned. The seed then goes on
/// without a sidecar, which the target's first open rebuilds. This is what refuses an in-process source whose live
/// search writer holds WAL frames. No sidecar at the source stages nothing.
pub(super) fn stage_search_sidecar(source_db: &Path, staged: &Path) -> Vec<(PathBuf, String)> {
    let sidecar = search_sidecar_path(source_db);
    let Some(stem) = sidecar.file_stem().and_then(|stem| stem.to_str()) else {
        return Vec::new();
    };
    let mut copies: Vec<(PathBuf, String)> = Vec::new();
    for name in sidecar_files(source_db, stem) {
        let source = source_db.with_file_name(&name);
        let copy = side_file(staged, &format!("-search{}", &name[stem.len()..]));
        let before = wal_len(&source);
        let copied = clone_or_copy(&source, &copy).is_ok();
        copies.push((copy, name));
        if !copied || wal_verdict(before, wal_len(&source)).is_err() {
            for (copy, _) in &copies {
                let _ = std::fs::remove_file(copy);
            }
            return Vec::new();
        }
    }
    copies
}

/// The names of the sidecar's database files in `db`'s folder, sorted; their `-wal`, `-shm` and `-journal` do not
/// end in `.db`. An unreadable folder has none.
fn sidecar_files(db: &Path, stem: &str) -> Vec<String> {
    let Some(Ok(entries)) = db.parent().map(std::fs::read_dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| name.starts_with(stem) && name.ends_with(".db"))
        .collect();
    names.sort();
    names
}
