//! `ScopeVerdict`: whether a named-path sync would index one root-relative path. Lead allowance (sync-sync-paths):
//! no sibling test; it is proven with `ScopeVerdict::of` through `sync_paths`' tests and the builder ZITs (see
//! `scope_verdict_of.rs`).

/// One path's reading against a root's scan settings: indexed (`InScope`), kept out by the root's scope matcher
/// (`Ignored`, `ScopeIgnore::ignores`), or a file discovery does not keep by its name (`NotIndexable`,
/// `is_source_file`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeVerdict {
    InScope,
    NotIndexable,
    Ignored,
}
