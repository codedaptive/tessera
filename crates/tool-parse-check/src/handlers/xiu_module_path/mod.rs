//! The tool of Xiu's C1 `codegraph_module_path` (server spec rule 62): its definition, its answer read in one state
//! of the index, and the tool that serves it.

mod answer_module_path;
mod handle_module_path;
mod module_path_definition;
mod module_path_json;
mod module_path_tool;
mod module_path_tool_call;
mod unsupported;
pub use answer_module_path::answer_module_path;
pub use handle_module_path::handle_module_path;
pub use module_path_definition::module_path_definition;
pub use module_path_json::module_path_json;
pub use module_path_tool::ModulePathTool;
pub(crate) use unsupported::unsupported;
#[cfg(test)]
mod module_path_definition_tests;
#[cfg(test)]
mod module_path_json_tests;
