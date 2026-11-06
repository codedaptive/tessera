//! resolve-base's modules from the resolve lane.

pub mod context;
pub mod driver;
pub mod import_path;
pub mod import_resolver;
pub mod import_text;
pub mod jsonc;
pub mod memo;
pub mod path_aliases;
pub mod paths;
pub mod project_config;
pub mod resurrect_ref;
pub mod store_context;
pub mod type_parameters;
pub mod types;
pub mod workspace_packages;
/// Export readers that work on a file's text alone, with no resolution context.
pub use import_resolver::default_export_binding;
/// Export readers that work on a file's text alone, with no resolution context.
pub use import_resolver::local_export_aliases;
#[cfg(any(test, feature = "test-support"))]
pub mod test_support;
