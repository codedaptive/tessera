//! Parse-tree reads for Xiu over a file's content, Rust and Python only (SPEC rules 63 and 64): a file's import
//! statements, one function's inline facts and one call's argument side effects. They write nothing.

mod arg_side_effects;
mod imports;
mod inline_facts;
mod utf16_column;
mod xiu_tree;
pub use arg_side_effects::{arg_side_effects, ArgSideEffectsAnswer, CallPosition};
pub use imports::{imports, ImportStatement, ImportsAnswer};
pub use inline_facts::{inline_facts, FunctionPosition, InlineBody, InlineFactsAnswer, InlineParam, InlineReason};
#[cfg(test)]
mod utf16_column_tests;
#[cfg(test)]
mod xiu_tree_tests;
