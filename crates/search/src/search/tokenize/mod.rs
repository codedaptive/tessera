//! search's modules from the tools lane.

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
