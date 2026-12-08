//! `answer_module_path`: Xiu's C1 answer, how other files name one file's items (server spec rules 57 and 62).
//!
//! It opens the index and reads files on disk, so it has no unit test: the ZITs of
//! crates/tool-parse-check/tests/parse_check/xiu_module_path.rs prove it.

use super::{module_path_json, unsupported};
use ::graph::disk::path_within_root;
use ::resolve::module_path;
use ::resolve_base::paths::lexical_normalize;
use ::resolve_base::store_context::StoreContext;
use ::server_core::projects::ProjectHandle;
use ::server_core::protocol::ToolResult;
use ::source_files::detect_language;
use ::tool_support::handlers::xiu::{bytes_hash, indexes_path, root_relative};
use ::tool_support::handlers::{answer_json_in_one_state, required_string, OneStateAnswer};
use ::tool_support::project::IndexedProject;
use ::shared::Language;
use serde_json::{json, Map, Value};
use std::path::Path;

/// Answers the `file` argument, a repo-relative or absolute path that need not exist, read as `language`, Tessera's
/// language name. A missing, empty or non-string `file` or `language` is an error; a language other than `rust` or
/// `python` answers `unsupported`. A path that leaves the root answers `not_found` with the file as asked. Otherwise
/// the answer names the file by its index key, with the hash of its disk bytes (null when it is not on disk), read in
/// one state of the index: a file on disk that the index reads, or that Tessera would index, as another language
/// answers `not_found`; any other file answers `module_path_json` of `module_path` over the index and the disk. The
/// answer reads `mod` declarations from disk, not the file's indexed rows, so a stale file is not caught up.
pub fn answer_module_path(project: &IndexedProject, args: &Map<String, Value>) -> ToolResult {
    let (file, language) = match (required_string(args, "file"), required_string(args, "language")) {
        (Ok(file), Ok(language)) => (file, language),
        (Err(error), _) | (_, Err(error)) => return error,
    };
    if !matches!(language, "rust" | "python") {
        return unsupported(language);
    }
    let root = project.root();
    let Some(rel) = inside_root(root, file) else {
        return ToolResult::text(
            json!({
                "file": file,
                "module_path": null,
                "not_found": format!("\"{file}\" is outside the project root {}.", root.display()),
            })
            .to_string(),
        );
    };
    let hash = path_within_root(root, file)
        .filter(|path| path.is_file())
        .and_then(|path| std::fs::read(path).ok())
        .map(|bytes| bytes_hash(&bytes));
    answer_json_in_one_state(project, |project| {
        let value = match other_language(project, &rel, language, hash.is_some()) {
            Some(words) => {
                let mut value = module_path_json(&rel, hash.as_deref(), language, None);
                value["not_found"] = json!(words);
                value
            }
            None => {
                let context = StoreContext::new(project.graph().store(), project.root());
                module_path_json(&rel, hash.as_deref(), language, module_path(&context, &rel, language).as_ref())
            }
        };
        OneStateAnswer::Answer {
            body: serde_json::to_string_pretty(&value).unwrap_or_default(),
            tail: String::new(),
            completeness: None,
            used: Vec::new(),
        }
    })
}

/// `file` resolved against `root` with `.` and `..` applied on the text, as the index's `/`-separated key; None when
/// it leaves the root, lexically or, for a path on disk, through a symlink.
fn inside_root(root: &Path, file: &str) -> Option<String> {
    let lexical = lexical_normalize(&root.join(file));
    let rel = root_relative(&lexical_normalize(root), &lexical)?;
    (!lexical.exists() || path_within_root(root, file).is_some()).then_some(rel)
}

/// Why `rel`, on disk when `on_disk`, is not a `language` file, in plain words: the index reads it as another
/// language, or it has no record and Tessera would index it as another. None for a file not on disk, and for one
/// read as `language` or as no language Tessera indexes.
fn other_language(project: &IndexedProject, rel: &str, language: &str, on_disk: bool) -> Option<String> {
    if !on_disk {
        return None;
    }
    let root = project.root();
    match project.graph().store().file_by_path(rel).ok().flatten() {
        Some(record) => (record.language.as_str() != language)
            .then(|| format!("{rel} is indexed as {}, not {language}.", record.language)),
        None => {
            let detected = detect_language(rel, None, None, Some(root));
            (indexes_path(root, rel) && detected != Language::Unknown && detected.as_str() != language)
                .then(|| format!("{rel} is a {detected} file, not {language}."))
        }
    }
}
