//! Resolve: linking calls, imports and inheritance to their definitions.
//!
//! The framework over an in-memory graph: `types` (the resolver's types), `context` (the read interface the
//! resolvers call, and its in-memory implementation), `name_match` (exact and qualified-name matching) and `driver`
//! (resolve in the fork's order, create the edges); and the ES-module family's import resolution: `import_text`,
//! `path_aliases`, `workspace_packages`, `project_config`, `import_path` and `import_resolver`. The lane guide
//! (docs/lanes/resolve.md) maps each to the fork. Owned by the resolve lane.

pub mod context;
pub mod driver;
pub mod import_path;
pub mod import_resolver;
pub mod import_text;
pub mod jsonc;
pub mod name_match;
pub mod objc;
pub mod path_aliases;
pub mod paths;
pub mod project_config;
pub mod resurrect_ref;
pub mod strip_comments;
pub mod swift;
pub mod type_parameters;
pub mod types;
pub mod workspace_packages;

#[cfg(test)]
mod test_support;
