//! Resolve: linking calls, imports and inheritance to their definitions.
//!
//! The framework over an in-memory graph: `types` (the resolver's types), `context` (the read interface the
//! resolvers call, and its in-memory implementation), `name_match` (exact and qualified-name matching, and for Swift
//! the instance-method strategies: typed receivers, chained calls, class receivers) and `driver`
//! (resolve in the fork's order, create the edges); and the ES-module family's import resolution: `import_text`,
//! `path_aliases`, `workspace_packages`, `project_config`, `import_path` and `import_resolver`. Over the index
//! database: `store_context` (the read interface over the store and the project root on disk) and `store_driver`
//! (the store's pending references resolved batch by batch and the outcome written back: the core of the fork's
//! `resolveAndPersistBatched`). The lane guide (docs/lanes/resolve.md) maps the others to the fork. Owned by the
//! resolve lane.
//! `synthesis` derives callback edges from the resolved graph (fork 4fdda779, callback-synthesizer.ts).

pub mod context;
pub mod driver;
pub mod frameworks;
pub mod import_path;
pub mod import_resolver;
pub mod import_text;
pub mod jsonc;
mod memo;
pub mod name_match;
pub mod objc;
pub mod path_aliases;
pub mod paths;
pub mod project_config;
pub mod resurrect_ref;
pub mod rust;
pub mod store_context;
pub mod store_driver;
pub mod strip_comments;
pub mod swift;
pub mod synthesis;
pub mod type_parameters;
pub mod types;
pub mod workspace_packages;

/// Export readers that work on a file's text alone, with no resolution context.
pub use import_resolver::{default_export_binding, local_export_aliases};

#[cfg(test)]
mod test_support;
