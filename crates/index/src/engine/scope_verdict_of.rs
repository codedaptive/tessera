//! `ScopeVerdict::of`: the in-scope test for one named path. Lead allowance (sync-sync-paths): no sibling test, since
//! outside source-files a `ScopeIgnore` comes only from `build_scope_ignore`, which reads the root and runs git;
//! `sync_paths`' tests and the builder ZITs prove it.

use std::collections::HashMap;
use std::path::Path;

use super::scope_verdict::ScopeVerdict;
use ::shared::Language;
use ::source_files::is_source_file;
use ::source_files::ScopeIgnore;

impl ScopeVerdict {
    /// The verdict on root-relative `path`: `Ignored` when `scope` ignores it, else `NotIndexable` when discovery
    /// would not keep it by its name (`is_source_file` with the project's extension `overrides`), else `InScope`.
    pub fn of(
        path: &str,
        root: &Path,
        overrides: Option<&HashMap<String, Language>>,
        scope: &ScopeIgnore,
    ) -> ScopeVerdict {
        if scope.ignores(path) {
            ScopeVerdict::Ignored
        } else if !is_source_file(path, overrides, Some(root)) {
            ScopeVerdict::NotIndexable
        } else {
            ScopeVerdict::InScope
        }
    }
}
