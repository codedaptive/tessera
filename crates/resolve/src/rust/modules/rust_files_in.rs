//! `rust_files_in`: the project's Rust files directly in a directory.

use std::collections::HashMap;
use std::sync::Arc;

use super::rust_parent_dir::rust_parent_dir;
use crate::rust::RustCx;

fn files_by_dir(cx: RustCx) -> Arc<HashMap<String, Arc<Vec<String>>>> {
    if let Some(hit) = cx.memo.files_by_dir.get("") {
        return hit;
    }
    let mut index: HashMap<String, Vec<String>> = HashMap::new();
    for file in cx.ctx.get_all_files().into_iter().filter(|f| f.ends_with(".rs")) {
        index.entry(rust_parent_dir(&file).to_string()).or_default().push(file);
    }
    let index = index.into_iter().map(|(dir, files)| (dir, Arc::new(files))).collect();
    cx.memo.files_by_dir.put(String::new(), Arc::new(index))
}

/// The project's indexed Rust files directly in `dir` (`""` is the root), in the index's order (fork 4fdda779
/// name-matcher.ts:10192-10208). The index's files are grouped by directory once per memo.
pub(crate) fn rust_files_in(dir: &str, cx: RustCx) -> Arc<Vec<String>> {
    files_by_dir(cx).get(dir).cloned().unwrap_or_default()
}
