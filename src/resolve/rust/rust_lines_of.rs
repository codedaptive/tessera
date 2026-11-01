//! `rust_lines_of`: a file's lines, read once per memo.

use std::sync::Arc;

use crate::resolve::context::file_lines;
use crate::resolve::rust::RustCx;

/// The lines of `file_path` as written (the fork's `getFileLines`), read once per memo; `None` for a file the context
/// cannot read.
pub(crate) fn rust_lines_of(file_path: &str, cx: RustCx) -> Option<Arc<Vec<String>>> {
    if let Some(hit) = cx.memo.lines.get(file_path) {
        return hit;
    }
    let lines = file_lines(cx.ctx, file_path).map(Arc::new);
    cx.memo.lines.put(file_path.to_string(), lines)
}
