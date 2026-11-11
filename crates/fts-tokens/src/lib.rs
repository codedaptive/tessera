//! fts-tokens (S-90), a leaf crate below `store` and `search`, which both count with it. It is
//! `search::tokenize`'s code; that copy goes when search imports this crate (S-90 step b).
//!
//! FTS5's `unicode61` tokenizer as the fork's `nodes_fts` table declares it (no options), so the search
//! index Tessera builds holds the tokens FTS5 would. `fts_tokens` is the tokenizer; the rest are SQLite's
//! fts5_unicode2.c tables and lookups behind it (category, fold, diacritics), ported value for value.

mod fts_token;
pub mod fts_tokens;
mod is_diacritic;
mod is_token_char;
mod remove_diacritic;
mod unicode61_category;
mod unicode61_category_data;
mod unicode61_category_map;
mod unicode61_fold;
pub use fts_token::FtsToken;
pub use fts_tokens::fts_tokens;
#[cfg(test)]
mod fts_tokens_tests;
#[cfg(test)]
mod is_diacritic_tests;
#[cfg(test)]
mod is_token_char_tests;
#[cfg(test)]
mod remove_diacritic_tests;
#[cfg(test)]
mod unicode61_category_tests;
#[cfg(test)]
mod unicode61_fold_tests;
