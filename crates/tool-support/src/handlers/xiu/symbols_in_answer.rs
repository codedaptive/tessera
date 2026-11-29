//! `SymbolsInAnswer`: Xiu's A2 answer, the symbols of one file.

use super::symbol_answer::SymbolAnswer;

/// A file's symbols as A2 answers them: the file, its disk hash, whether it is stale, and its symbols. The file-level
/// hash and stale flag cover every symbol.
#[derive(Debug, Clone, PartialEq)]
pub struct SymbolsInAnswer {
    pub file: String,
    pub hash: String,
    pub stale: bool,
    pub symbols: Vec<SymbolAnswer>,
}
