//! `<program> symbol`, `<program> symbols-in`, `<program> changed` and `<program> parse-check`: the CLI forms of
//! the Xiu tools `codegraph_symbol`, `codegraph_symbols_in`, `codegraph_changed` and `codegraph_parse_check`, each
//! a `XiuForm`. `xiu_command` runs the first three; `parse_check_command` runs its own, as it also reads stdin.

mod answer_span;
mod answer_word;
mod changed_command;
mod parse_check_command;
mod parse_xiu_cli_args;
mod render_changed_text;
mod render_parse_check_text;
mod render_symbol_text;
mod render_symbols_in_text;
mod symbol_command;
mod symbols_in_command;
mod write_xiu_answer;
mod xiu_cli_args;
mod xiu_command;
mod xiu_form;
mod xiu_state_lines;
pub use changed_command::changed_command;
pub use parse_check_command::parse_check_command;
pub use symbol_command::symbol_command;
pub use symbols_in_command::symbols_in_command;
#[cfg(test)]
mod answer_span_tests;
#[cfg(test)]
mod answer_word_tests;
#[cfg(test)]
mod changed_command_tests;
#[cfg(test)]
mod parse_check_command_tests;
#[cfg(test)]
mod parse_xiu_cli_args_tests;
#[cfg(test)]
mod render_changed_text_tests;
#[cfg(test)]
mod render_parse_check_text_tests;
#[cfg(test)]
mod render_symbol_text_tests;
#[cfg(test)]
mod render_symbols_in_text_tests;
#[cfg(test)]
mod symbol_command_tests;
#[cfg(test)]
mod symbols_in_command_tests;
#[cfg(test)]
mod write_xiu_answer_tests;
#[cfg(test)]
mod xiu_state_lines_tests;
