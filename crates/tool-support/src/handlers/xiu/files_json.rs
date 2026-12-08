//! `files_json`: the `files` array of a Xiu Part B answer (server spec rule 57).
//!
//! It reads files on disk and the index's store, so it has no unit test. The integration tests in
//! `crates/tessera/tests/tools/xiu_references.rs` (`zit_xiu_references_rust`, `zit_xiu_references_python`,
//! `zit_xiu_references_stale_file_omits_places`), `xiu_reachable.rs` and `xiu_orphaned_by.rs` prove it through B1-B3.

use super::{bytes_hash, file_stale};
use crate::completeness::stale_files;
use crate::project::IndexedProject;
use ::graph::disk::path_within_root;
use ::server_core::projects::ProjectHandle;
use serde_json::{json, Value};
use std::collections::BTreeSet;

/// One `{"file", "hash", "stale"}` entry per distinct path of `paths`, in path order (rule 33's hash and `stale`):
/// `hash` is `bytes_hash` of the file's disk bytes, or null when it cannot be read, and `stale` is `file_stale`
/// against the record the index holds now. A path whose real location is not under the root has a null hash; it is
/// stale only when the index holds a record for it and `stale_files` lists it (a used file gone from disk).
pub fn files_json(project: &IndexedProject, paths: &[&str]) -> Value {
    let distinct: BTreeSet<&str> = paths.iter().copied().collect();
    let entries: Vec<Value> = distinct
        .into_iter()
        .map(|file| match path_within_root(project.root(), file) {
            Some(path) => json!({
                "file": file,
                "hash": std::fs::read(&path).ok().map(|bytes| bytes_hash(&bytes)),
                "stale": file_stale(project, file, &path),
            }),
            None => json!({"file": file, "hash": null, "stale": gone_stale(project, file)}),
        })
        .collect();
    Value::Array(entries)
}

/// Whether the index holds a record for `file` and `stale_files` lists it.
fn gone_stale(project: &IndexedProject, file: &str) -> bool {
    project
        .graph()
        .store()
        .file_by_path(file)
        .ok()
        .flatten()
        .is_some_and(|record| !stale_files(project.root(), &[record]).is_empty())
}
