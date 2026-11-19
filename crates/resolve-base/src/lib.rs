//! Resolve: linking calls, imports and inheritance to their definitions.
//!
//! The framework over an in-memory graph: `types` (the resolver's types), `context` (the read interface the
//! resolvers call, and its in-memory implementation), and `driver`. The `::resolve` crate supplies `name_match`
//! and the resolution drivers, including `store_driver`, which resolves pending references batch by batch
//! and writes the outcome back: the core of the fork's `resolveAndPersistBatched`.
//! ES-module import resolution includes `import_text`, `path_aliases`, `workspace_packages`, `project_config`,
//! `import_path` and `import_resolver`. Over the index database, `store_context` supplies the read interface
//! over the store and the project root on disk. The lane guide (docs/lanes/resolve.md) maps the resolvers
//! to the fork. `module_config` snapshots the module-config files so a sync can tell which config edits move
//! imports. `cargo_manifest` reads Cargo manifests: their dependencies, targets and the workspace's crate
//! map. The framework also supplies path and type-parameter helpers,
//! memoization, and reference resurrection.

pub mod cargo_manifest;
pub mod context;
pub mod driver;
pub mod import_path;
pub mod import_resolver;
pub mod import_text;
pub mod jsonc;
pub mod memo;
pub mod module_config;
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
