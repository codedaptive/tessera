//! Reading a root's record (fork 4fdda779 project-registry.ts:276-280).

use super::{parse_record, record_path, RegisteredProject};
use shared::git::canonical_path;
use std::path::Path;

/// The record of `root` (by its canonical path), or None when there is none, it does not parse, or it names another
/// root. Takes no lock: records are replaced by rename, so each read sees a whole one.
pub fn registered_project_of(state_dir: &Path, root: &Path) -> Option<RegisteredProject> {
    let canonical = canonical_path(root).to_string_lossy().into_owned();
    let text = std::fs::read_to_string(record_path(state_dir, &canonical)).ok()?;
    parse_record(&text, &canonical)
}
