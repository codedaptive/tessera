//! A file's lines.

use super::file_lines::file_lines;
use crate::resolve::context::MemoryContext;

#[test]
fn lines_split_at_lf_or_crlf_and_a_missing_file_is_none() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.rs", "one\r\ntwo\nthree");
    assert_eq!(file_lines(&ctx, "a.rs").unwrap(), ["one", "two", "three"]);
    assert!(file_lines(&ctx, "b.rs").is_none());
}
