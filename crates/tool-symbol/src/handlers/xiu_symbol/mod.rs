//! Xiu's A1 `codegraph_symbol` (one symbol's place, byte span, file hash and source) and A2 `codegraph_symbols_in`
//! (every symbol of one file): their definitions, their answers, and the tools that serve them (server spec rules
//! 33-36). The group reads only tool-support, shared, server-core, source-files, graph, repo-state and serde_json.

mod answer_symbol;
mod answer_symbols_in;
mod catch_up;
mod file_stale;
mod handle_symbol;
mod handle_symbols_in;
mod id_file;
mod indexes_path;
mod root_relative;
mod symbol_answer_of;
mod symbol_definition;
mod symbol_lookup;
mod symbol_tool;
mod symbol_tool_call;
mod symbols_in_definition;
mod symbols_in_tool;
mod symbols_in_tool_call;
pub use answer_symbol::answer_symbol;
pub use answer_symbols_in::answer_symbols_in;
use catch_up::catch_up;
use file_stale::file_stale;
pub use handle_symbol::handle_symbol;
pub use handle_symbols_in::handle_symbols_in;
use id_file::id_file;
use indexes_path::indexes_path;
use root_relative::root_relative;
use symbol_answer_of::symbol_answer_of;
pub use symbol_definition::symbol_definition;
use symbol_lookup::symbol_lookup;
pub use symbol_tool::SymbolTool;
pub use symbols_in_definition::symbols_in_definition;
pub use symbols_in_tool::SymbolsInTool;
#[cfg(test)]
mod indexes_path_tests;
#[cfg(test)]
mod root_relative_tests;
#[cfg(test)]
mod symbol_answer_of_tests;
#[cfg(test)]
mod symbol_definition_tests;
#[cfg(test)]
mod symbols_in_definition_tests;
