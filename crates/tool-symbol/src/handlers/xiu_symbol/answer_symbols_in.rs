//! `answer_symbols_in`: Xiu's A2 answer, the symbols of one file.

use super::indexes_path::NOT_INDEXED;
use super::{file_stale, indexes_path, root_relative, symbol_answer_of};
use ::graph::disk::path_within_root;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::{FreshSync, ToolResult};
use ::tool_support::file_symbol_nodes;
use ::tool_support::handlers::error_result;
use ::tool_support::handlers::xiu::{bytes_hash, catch_up, is_stale, SymbolsInAnswer};
use ::tool_support::project::IndexedProject;
use serde_json::{json, Map, Value};
use std::path::{Path, PathBuf};

/// Answers the `file` argument, a repo-relative or absolute path, always as JSON (server spec rule 32). A path that
/// leaves the root or is no regular file is a `not_found` miss. A file with no index record that Tessera does not
/// index (`indexes_path`) answers `not_indexed` with its disk hash and no symbols, never stale (rule 35). Otherwise a
/// stale file is caught up once when `fresh_sync` is lent (rule 36) and read again after it; still stale, it answers
/// `stale: true` with its disk hash and no symbols. A fresh file answers each indexed symbol with its lines and byte
/// span in the raw disk bytes.
/// The hash and the byte spans always come from one read, the last one taken, so a write during the call never
/// pairs one version's offsets with another's hash. Only a missing, non-string or empty `file` is an error.
pub fn answer_symbols_in(
    project: &IndexedProject,
    args: &Map<String, Value>,
    fresh_sync: Option<&dyn FreshSync>,
) -> ToolResult {
    let Some(file) = args
        .get("file")
        .and_then(Value::as_str)
        .filter(|file| !file.is_empty())
    else {
        return error_result("file must be a non-empty string");
    };
    let root = project.root();
    let Some((mut path, mut rel, mut bytes)) = on_disk(root, file) else {
        return no_file(file, root);
    };
    let record = project.graph().store().file_by_path(&rel).ok().flatten();
    if record.is_none() && !indexes_path(root, &rel) {
        return answered(SymbolsInAnswer {
            hash: bytes_hash(&bytes),
            file: rel,
            stale: false,
            not_indexed: Some(NOT_INDEXED.into()),
            symbols: Vec::new(),
        });
    }
    let mut stale = is_stale(record.as_ref(), &path);
    if let (true, Some(fresh_sync)) = (stale, fresh_sync) {
        catch_up(project, fresh_sync);
        let Some(reread) = on_disk(root, file) else {
            return no_file(file, root);
        };
        (path, rel, bytes) = reread;
        stale = file_stale(project, &rel, &path);
    }
    let hash = bytes_hash(&bytes);
    let symbols = if stale {
        Vec::new()
    } else {
        file_symbol_nodes(project.graph(), &rel)
            .iter()
            .map(|node| symbol_answer_of(node, Some(&bytes), &hash, false))
            .collect()
    };
    answered(SymbolsInAnswer {
        file: rel,
        hash,
        stale,
        not_indexed: None,
        symbols,
    })
}

/// The real path of `file` inside `root`, its path relative to the canonical root in the index's `/`-separated
/// form, and its raw bytes from one read; None when it leaves the root, is no regular file or cannot be read.
fn on_disk(root: &Path, file: &str) -> Option<(PathBuf, String, Vec<u8>)> {
    let path = path_within_root(root, file).filter(|path| path.is_file())?;
    let rel = root_relative(root, &path)?;
    let bytes = std::fs::read(&path).ok()?;
    Some((path, rel, bytes))
}

/// The miss for a `file` that is not a readable file inside `root`: JSON like every answer (server spec rule 32),
/// the file as asked, no symbols and no hash (there are no bytes to hash), and the reason in plain words. An answer,
/// not an error.
fn no_file(file: &str, root: &Path) -> ToolResult {
    ToolResult::text(
        json!({
            "file": file,
            "symbols": [],
            "not_found": format!("No file \"{file}\" in {}.", root.display()),
        })
        .to_string(),
    )
}

fn answered(answer: SymbolsInAnswer) -> ToolResult {
    ToolResult::text(answer.to_json().to_string())
}
