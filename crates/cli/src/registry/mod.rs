//! The command-line tool registry and project-tool call tests.

pub mod tool_registry;
pub use tool_registry::tool_registry;
#[cfg(test)]
mod tool_registry_tests;

#[cfg(any(test, feature = "test-support"))]
pub mod index_root_fixture_tests;

#[cfg(test)]
mod project_tool_call_tests;
