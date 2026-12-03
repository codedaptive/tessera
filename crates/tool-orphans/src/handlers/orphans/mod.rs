//! `codegraph_orphans`: its definition, its call's inputs, its answer read from one state of the index and rendered,
//! and the tool that serves it.

mod handle_orphans;
mod orphans_args;
mod orphans_definition;
mod orphans_text;
mod orphans_tool;
mod orphans_tool_call;
mod read_orphans_args;
mod render_orphans_answer;
pub use handle_orphans::handle_orphans;
pub use orphans_args::OrphansArgs;
pub use orphans_definition::orphans_definition;
pub use orphans_text::orphans_text;
pub use orphans_tool::OrphansTool;
pub use read_orphans_args::read_orphans_args;
#[cfg(test)]
mod handle_orphans_tests;
#[cfg(test)]
mod orphans_definition_tests;
#[cfg(test)]
mod orphans_text_tests;
#[cfg(test)]
mod orphans_tool_call_tests;
#[cfg(test)]
mod read_orphans_args_tests;
#[cfg(test)]
mod render_orphans_answer_tests;
