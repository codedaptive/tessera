//! `answer_imports`: Xiu's C2 answer, each import statement in one file (server spec rules 57 and 63).
//!
//! It opens the index and reads files on disk, so it has no unit test: the integration tests of
//! crates/tool-parse-check/tests/parse_check/xiu_imports.rs prove it.

use super::answer_missing::answer_missing;
use super::imports_json;
use crate::handlers::xiu_module_path::{in_one_state, inside_root, unsupported};
use ::extract::xiu_reads::{imports, ImportsAnswer};
use ::graph::disk::path_within_root;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{FreshSync, ToolResult};
use ::shared::{FileRecord, Language};
use ::source_files::detect_language;
use ::tool_support::handlers::required_string;
use ::tool_support::handlers::xiu::{
    bytes_hash, catch_up, files_json, indexes_path, is_stale, root_relative, NOT_INDEXED,
};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// A file read from disk: its real path, its index key and its raw bytes, from one read.
type OnDisk = (PathBuf, String, Vec<u8>);

/// Answers the `file` argument, a repo-relative or absolute path, as JSON. A missing, empty or non-string `file` is
/// an error. A path that leaves the root, or that is on disk inside it but is no readable regular file, is a
/// `not_found` miss; a path inside the root that is not on disk is answered as `answer_missing` does. A file on disk with no
/// index record that Tessera does not index (`indexes_path`) answers `not_indexed` with its disk hash and no
/// imports, never stale (rule 35). A file whose language (its index record's, else detected from its name and
/// content) is other than Rust or Python answers `unsupported` with no catch-up (rule 57). Otherwise a stale file is
/// caught up once when `fresh_sync` is lent (rule 36) and read again after it, answering as `answer_missing` when it
/// is gone; still stale, it answers `stale: true` with its disk hash and no imports, and a fresh file answers each
/// import statement of its content. The hash and the statements come from one read, the last one taken. The
/// `not_indexed`, stale and fresh answers, which read the file's bytes, end with `files` (`files_json` of the file);
/// the misses and `unsupported` carry none. Each answer but the miss carries the index state it is given in.
pub fn answer_imports(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<&dyn FreshSync>,
) -> ToolResult {
    let file = match required_string(args, "file") {
        Ok(file) => file,
        Err(error) => return error,
    };
    let root = project.root();
    let Some(rel) = inside_root(root, file) else {
        return no_file(file, root);
    };
    let Some((path, rel, bytes)) = on_disk(root, file) else {
        return miss(project, file, &rel, fresh_sync);
    };
    let record = project.graph().store().file_by_path(&rel).ok().flatten();
    if record.is_none() && !indexes_path(root, &rel) {
        let value = imports_json(&rel, Some(&bytes_hash(&bytes)), false, Some(NOT_INDEXED), &[]);
        return in_one_state(project, with_files(project, value, &rel));
    }
    let language = match &record {
        Some(record) => record.language,
        None => detect_language(&rel, Some(&String::from_utf8_lossy(&bytes)), None, Some(root)),
    };
    if !matches!(language, Language::Rust | Language::Python) {
        return unsupported(project, language.as_str());
    }
    read_imports(project, file, (path, rel, bytes), record, fresh_sync)
}

/// The stale check, the catch-up and the imports read for `file`, first read as the `OnDisk` tuple with `record` its
/// index record: the answer `answer_imports` gives for a Rust or Python file on disk.
fn read_imports(
    project: &IndexedProject,
    file: &str,
    (mut path, mut rel, mut bytes): OnDisk,
    mut record: Option<FileRecord>,
    fresh_sync: Option<&dyn FreshSync>,
) -> ToolResult {
    let store = project.graph().store();
    let mut stale = is_stale(record.as_ref(), &path);
    if let (true, Some(fresh_sync)) = (stale, fresh_sync) {
        catch_up(project, fresh_sync);
        let Some(reread) = on_disk(project.root(), file) else {
            return miss(project, file, &rel, None);
        };
        (path, rel, bytes) = reread;
        record = store.file_by_path(&rel).ok().flatten();
        stale = is_stale(record.as_ref(), &path);
    }
    let found = match record.filter(|_| !stale) {
        Some(record) => match imports(&String::from_utf8_lossy(&bytes), record.language) {
            ImportsAnswer::Imports(found) => found,
            ImportsAnswer::Unsupported => return unsupported(project, record.language.as_str()),
        },
        None => Vec::new(),
    };
    let value = imports_json(&rel, Some(&bytes_hash(&bytes)), stale, None, &found);
    in_one_state(project, with_files(project, value, &rel))
}

/// `value`, the answer for the on-disk file `rel`, ending with `files`: `files_json` of `rel` (rule 57).
fn with_files(project: &IndexedProject, mut value: Value, rel: &str) -> Value {
    value["files"] = files_json(project, &[rel]);
    value
}

/// The real path of `file` inside `root`, its path relative to the canonical root in the index's `/`-separated
/// form, and its raw bytes from one read; None when it leaves the root, is not on disk, is no regular file or cannot
/// be read.
fn on_disk(root: &Path, file: &str) -> Option<OnDisk> {
    let path = path_within_root(root, file).filter(|path| path.is_file())?;
    let rel = root_relative(root, &path)?;
    let bytes = std::fs::read(&path).ok()?;
    Some((path, rel, bytes))
}

/// The answer for `file`, inside the root as the key `rel`, when `on_disk` reads no bytes of it: the `not_found` miss
/// for a path that is on disk (no readable regular file), else `answer_missing` with `fresh_sync`.
fn miss(project: &IndexedProject, file: &str, rel: &str, fresh_sync: Option<&dyn FreshSync>) -> ToolResult {
    let root = project.root();
    if root.join(rel).exists() {
        return no_file(file, root);
    }
    answer_missing(project, rel, fresh_sync)
}

/// The miss for a `file` that leaves `root`, or is on disk inside it but is no readable regular file: the file as
/// asked, no imports and no hash (there are no bytes to hash), and the reason in plain words. An answer, not an
/// error, and given with no index state.
fn no_file(file: &str, root: &Path) -> ToolResult {
    ToolResult::text(
        json!({
            "file": file,
            "imports": [],
            "not_found": format!("No file \"{file}\" in {}.", root.display()),
        })
        .to_string(),
    )
}
