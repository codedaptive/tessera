//! cobol.ts's `.replace(/^['"]|['"]$/g, '')`: one quote off each end. The helper lives once in extract-base
//! (`tree_sitter::strip_quotes`), shared with CFML; COBOL reaches it through this name.

pub(crate) use ::extract_base::tree_sitter::strip_quotes;
