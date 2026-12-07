//! A file's import statements (SPEC rule 63), Rust `use` and `extern crate` declarations and Python `import` statements.

mod compact;
mod import_statement;
mod imports;
mod imports_answer;
mod python_import;
mod rust_import;
mod statement_at;
mod use_names;
pub use import_statement::ImportStatement;
pub use imports::imports;
pub use imports_answer::ImportsAnswer;
#[cfg(test)]
mod compact_tests;
#[cfg(test)]
mod imports_tests;
#[cfg(test)]
mod python_import_tests;
#[cfg(test)]
mod rust_import_tests;
#[cfg(test)]
mod statement_at_tests;
#[cfg(test)]
mod use_names_tests;
