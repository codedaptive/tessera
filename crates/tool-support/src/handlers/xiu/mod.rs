//! Shared helpers for Xiu's A1 and A2 answers: a file's disk hash, whether it is stale against its index record, the
//! byte span of a stored line and column range, the symbol id, and the answers' shapes and JSON. tool-node's
//! `is_file_stale_on_disk` uses `is_stale` now; the A1 and A2 tools that use the rest come in a later round.

pub mod byte_range;
pub mod candidates_json;
pub mod disk_hash;
pub mod is_stale;
pub mod symbol_answer;
mod symbol_answer_to_json;
pub mod symbol_id;
mod symbol_id_display;
mod symbol_id_parse;
pub mod symbols_in_answer;
mod symbols_in_answer_to_json;
pub use byte_range::byte_range;
pub use candidates_json::candidates_json;
pub use disk_hash::disk_hash;
pub use is_stale::is_stale;
pub use symbol_answer::SymbolAnswer;
pub use symbol_id::SymbolId;
pub use symbols_in_answer::SymbolsInAnswer;
#[cfg(test)]
mod byte_range_tests;
#[cfg(test)]
mod candidates_json_tests;
#[cfg(test)]
mod symbol_answer_to_json_tests;
#[cfg(test)]
mod symbol_id_display_tests;
#[cfg(test)]
mod symbol_id_parse_tests;
#[cfg(test)]
mod symbols_in_answer_to_json_tests;
