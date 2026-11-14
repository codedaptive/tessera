//! The Rust and Swift parses the orphan rules read (fork orphans.ts `parseRust` / `parseSwift`): test and entry
//! attributes, `#[cfg(test)]` module ranges, Swift type paths and protocol requirements, reduced to positions so the
//! tree is freed at once.

mod add_decl;
mod decl;
mod file_parse;
mod file_parse_decls_at;
mod line_span;
mod parse_rust;
mod parse_swift;
mod parse_tree;
mod point_row_col;
mod swift_protocol_requirements;
pub use decl::Decl;
pub use file_parse::FileParse;
pub use line_span::LineSpan;
pub use parse_rust::parse_rust;
pub use parse_swift::parse_swift;
#[cfg(test)]
mod add_decl_tests;
#[cfg(test)]
mod decl_tests;
#[cfg(test)]
mod file_parse_decls_at_tests;
#[cfg(test)]
mod file_parse_tests;
#[cfg(test)]
mod line_span_tests;
#[cfg(test)]
mod parse_rust_tests;
#[cfg(test)]
mod parse_swift_tests;
#[cfg(test)]
mod parse_tree_tests;
#[cfg(test)]
mod point_row_col_tests;
#[cfg(test)]
mod swift_protocol_requirements_tests;
