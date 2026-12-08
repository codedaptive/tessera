//! `answer_imports`: Xiu's C2 answer, each import statement in one file (server spec rules 57 and 63).
//!
//! It opens the index and reads files on disk, so it has no unit test: the ZITs of
//! crates/tool-parse-check/tests/parse_check/xiu_imports.rs prove it.

use super::imports_json;
use crate::handlers::xiu_module_path::unsupported;
use ::extract::xiu_reads::{imports, ImportsAnswer};
use ::graph::disk::path_within_root;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{FreshSync, ToolResult};
use ::tool_support::handlers::xiu::{bytes_hash, catch_up, indexes_path, is_stale, root_relative, NOT_INDEXED};
use ::tool_support::handlers::{answer_json_in_one_state, required_string, OneStateAnswer};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// Answers the `file` argument, a repo-relative or absolute path, as JSON. A missing, empty or non-string `file` is
/// an error. A path that leaves the root or is no regular file is a `not_found` miss. A file with no index record
/// that Tessera does not index (`indexes_path`) answers `not_indexed` with its disk hash and no imports, never stale
/// (rule 35). Otherwise a stale file is caught up once when `fresh_sync` is lent (rule 36) and read again after it;
/// still stale, it answers `stale: true` with its disk hash and no imports. A fresh file in a language other than
/// Rust or Python, as its index record names it, answers `unsupported`; any other answers each import statement of
/// its content. The hash and the statements come from one read, the last one taken. Each answer but the miss and
/// `unsupported` carries the index state it is given in.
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
    let Some((mut path, mut rel, mut bytes)) = on_disk(root, file) else {
        return no_file(file, root);
    };
    let store = project.graph().store();
    let mut record = store.file_by_path(&rel).ok().flatten();
    if record.is_none() && !indexes_path(root, &rel) {
        return in_one_state(project, imports_json(&rel, &bytes_hash(&bytes), false, Some(NOT_INDEXED), &[]));
    }
    let mut stale = is_stale(record.as_ref(), &path);
    if let (true, Some(fresh_sync)) = (stale, fresh_sync) {
        catch_up(project, fresh_sync);
        let Some(reread) = on_disk(root, file) else {
            return no_file(file, root);
        };
        (path, rel, bytes) = reread;
        record = store.file_by_path(&rel).ok().flatten();
        stale = is_stale(record.as_ref(), &path);
    }
    let found = match record.filter(|_| !stale) {
        Some(record) => match imports(&String::from_utf8_lossy(&bytes), record.language) {
            ImportsAnswer::Imports(found) => found,
            ImportsAnswer::Unsupported => return unsupported(record.language.as_str()),
        },
        None => Vec::new(),
    };
    in_one_state(project, imports_json(&rel, &bytes_hash(&bytes), stale, None, &found))
}

/// The real path of `file` inside `root`, its path relative to the canonical root in the index's `/`-separated
/// form, and its raw bytes from one read; None when it leaves the root, is no regular file or cannot be read.
fn on_disk(root: &Path, file: &str) -> Option<(PathBuf, String, Vec<u8>)> {
    let path = path_within_root(root, file).filter(|path| path.is_file())?;
    let rel = root_relative(root, &path)?;
    let bytes = std::fs::read(&path).ok()?;
    Some((path, rel, bytes))
}

/// The miss for a `file` that is not a readable file inside `root`: the file as asked, no imports and no hash (there
/// are no bytes to hash), and the reason in plain words. An answer, not an error.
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

/// `value` answered with the index state it is given in (`indexState`), and no completeness.
fn in_one_state(project: &IndexedProject, value: Value) -> ToolResult {
    let body = serde_json::to_string_pretty(&value).unwrap_or_default();
    answer_json_in_one_state(project, |_| OneStateAnswer::Answer {
        body: body.clone(),
        tail: String::new(),
        completeness: None,
        used: Vec::new(),
    })
}
