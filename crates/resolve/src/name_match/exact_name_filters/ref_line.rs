//! `ref_line`: the line a reference is written on, and its column there in bytes.

use crate::rust::rust_byte_column;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::types::UnresolvedRef;

/// The text of `r`'s line (1-based, without its `\r`) and `r`'s column as a byte offset into it: the index stores
/// columns in UTF-16 units, as the fork's string indexing reads them, and Rust indexes text by bytes. `None` when the
/// file cannot be read or has no such line (fork `name-matcher.ts:4541-4543`).
pub(crate) fn ref_line(r: &UnresolvedRef, ctx: &dyn ResolutionContext) -> Option<(String, usize)> {
    let source = ctx.read_file(&r.file_path)?;
    let line = source.split('\n').nth(usize::try_from(r.line.checked_sub(1)?).ok()?)?;
    let line = line.strip_suffix('\r').unwrap_or(line);
    Some((line.to_owned(), rust_byte_column(line, r.column)))
}
