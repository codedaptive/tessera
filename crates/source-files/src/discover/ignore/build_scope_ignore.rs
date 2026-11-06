//! `build_scope_ignore`: the workspace-scope matcher for a root.

use std::path::Path;

use crate::discover::defaults_only_ignore;
use crate::discover::include_static_roots;
use crate::discover::list_git_ignored_directories;
use crate::discover::optional_rules;
use crate::discover::build_default_ignore;
use crate::discover::discover_embedded_repo_roots;
use crate::discover::ScanConfig;
use crate::discover::ScopeIgnore;

/// The fork's `buildScopeIgnore`. `embedded_roots` are the embedded repo roots when the caller already knows them
/// (the scan finds them while listing files); with `None` they are discovered here.
pub fn build_scope_ignore(root: &Path, config: &ScanConfig, embedded_roots: Option<&[String]>) -> ScopeIgnore {
    let roots = embedded_roots.map_or_else(|| discover_embedded_repo_roots(root, config), <[String]>::to_vec);
    let mut embedded: Vec<(String, _)> =
        roots.into_iter().map(|rel| (rel.clone(), build_default_ignore(&root.join(&rel)))).collect();
    // Longest root first: a path in a nested embedded repo takes the innermost repo's rules.
    embedded.sort_by_key(|(rel, _)| std::cmp::Reverse(rel.len()));
    let include = optional_rules(&config.include);
    let include_roots = if include.is_some() { include_static_roots(&config.include) } else { Vec::new() };
    ScopeIgnore {
        root_matcher: build_default_ignore(root),
        embedded,
        defaults: defaults_only_ignore(),
        exclude: optional_rules(&config.exclude),
        include,
        include_roots,
        git_ignored_dirs: list_git_ignored_directories(root).into_iter().collect(),
    }
}
