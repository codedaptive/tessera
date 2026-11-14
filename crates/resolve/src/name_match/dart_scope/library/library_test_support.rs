//! Test support for the Dart library model: a context holding some files, and the model's memos over it.

use super::library_cx::LibraryCx;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;

/// Run `f` over a fresh model whose context holds `files` (path, text), each indexed and on disk.
pub(crate) fn with_files<T>(files: &[(&str, &str)], f: impl FnOnce(&mut LibraryCx<'_>) -> T) -> T {
    let mut ctx = MemoryContext::default();
    for (path, text) in files {
        ctx.add_file(path, text);
    }
    LibraryCx::with(&ctx, &ExactNameMemo::default(), f)
}
