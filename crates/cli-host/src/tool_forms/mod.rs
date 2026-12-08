//! The CLI forms of the grep, blast, suspects, orphans, symbol, symbols-in, changed, references, reachable,
//! orphaned-by, module-path, imports, inline-check and parse-check tools: `<program> grep`, `<program> blast`,
//! `<program> suspects`, `<program> orphans`, `<program> symbol`, `<program> symbols-in`, `<program> changed`,
//! `<program> references`, `<program> reachable`, `<program> orphaned-by`, `<program> module-path`,
//! `<program> imports`, `<program> inline-check`, `<program> parse-check`, and the server's nested-repo check for
//! blast and orphans (`ToolFormIndexGate`).

pub mod grep;
pub mod blast;
pub mod suspects;
pub mod orphans;
pub mod xiu;
mod commander_options;
#[cfg(test)]
mod commander_options_tests;
mod commander_scan;
#[cfg(test)]
mod commander_scan_tests;
mod commander_scan_type;
mod ask_tool_form;
mod tool_form_index_gate;
#[cfg(test)]
mod tool_form_index_gate_tests;
mod has_files_under;
#[cfg(test)]
mod has_files_under_tests;
mod write_tool_form_result;
#[cfg(test)]
mod write_tool_form_result_tests;
pub use blast::blast_command;
pub use grep::grep_command;
pub use orphans::orphans_command;
pub use suspects::suspects_command;
pub use tool_form_index_gate::ToolFormIndexGate;
pub use xiu::{
    changed_command, imports_command, inline_check_command, module_path_command, orphaned_by_command,
    parse_check_command, reachable_command, references_command, symbol_command, symbols_in_command,
};
