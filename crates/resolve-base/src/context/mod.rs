//! The read interface the resolvers call, and its in-memory implementation.

pub mod file_lines;
mod memory_context;
mod memory_context_add_disk_file;
mod memory_context_add_file;
mod memory_context_add_node;
mod memory_context_record_supertype;
mod memory_context_record_unresolved_supertype;
mod memory_context_resolution;
mod next_supertype_generation;
mod resolution_context;
pub use file_lines::file_lines;
pub(crate) use next_supertype_generation::next_supertype_generation;
pub use memory_context::MemoryContext;
pub use resolution_context::ResolutionContext;
#[cfg(test)]
mod file_lines_tests;
#[cfg(test)]
mod memory_context_record_supertype_tests;
#[cfg(test)]
mod memory_context_record_unresolved_supertype_tests;
#[cfg(test)]
mod memory_context_resolution_tests;
#[cfg(test)]
mod next_supertype_generation_tests;
#[cfg(test)]
mod resolution_context_tests;
