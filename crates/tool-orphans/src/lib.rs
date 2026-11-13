//! The `codegraph_orphans` tool: the functions, methods and types a branch added since the merge base of a base ref
//! and HEAD that nothing uses (fork src/extensions/queries/orphans at 4fdda779). The diff source and the store reads
//! blast already shares are tool-support's `queries_shared`. The index and the file reads sit behind the
//! `OrphansStore` and `OrphansIo` traits; this crate has no implementation of them and no tool handler.

pub mod freshness;
pub mod handlers;
pub mod orphans;
pub mod parse;
pub mod render;
pub mod report;
