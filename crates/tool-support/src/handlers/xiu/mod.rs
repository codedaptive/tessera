//! Shared helpers for Xiu's A1 and A2 answers: the hash of a file's bytes as read from disk, whether
//! it is stale against its index record, the one bounded sync that catches a stale file up (`catch_up`), the byte
//! span of a stored line and column range in raw disk bytes, the symbol id, and the answers' shapes and JSON. The A1
//! and A2 tools that use them are tool-symbol's `handlers::xiu_symbol`; tool-node's `is_file_stale_on_disk` also uses
//! `is_stale`. `catch_up` is used by tool-symbol, tool-explore's `explore_parts` and tool-node.

pub mod byte_range;
pub mod bytes_hash;
pub mod candidates_json;
pub mod catch_up;
pub mod is_stale;
pub mod symbol_answer;
mod symbol_answer_to_json;
pub mod symbol_id;
mod symbol_id_display;
mod symbol_id_parse;
pub mod symbols_in_answer;
mod symbols_in_answer_to_json;
pub use byte_range::byte_range;
pub use bytes_hash::bytes_hash;
pub use candidates_json::candidates_json;
pub use catch_up::catch_up;
pub use is_stale::is_stale;
pub use symbol_answer::SymbolAnswer;
pub use symbol_id::SymbolId;
pub use symbols_in_answer::SymbolsInAnswer;
#[cfg(test)]
mod byte_range_tests;
#[cfg(test)]
mod bytes_hash_tests;
#[cfg(test)]
mod candidates_json_tests;
#[cfg(test)]
mod catch_up_tests;
#[cfg(test)]
mod symbol_answer_to_json_tests;
#[cfg(test)]
mod symbol_id_display_tests;
#[cfg(test)]
mod symbol_id_parse_tests;
#[cfg(test)]
mod symbols_in_answer_to_json_tests;
