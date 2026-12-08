//! `build_scope_ignore_with`: the workspace-scope matcher for a root, with a given `Vcs`.

use std::path::Path;

use crate::discover::build_default_ignore_with;
use crate::discover::defaults_only_ignore;
use crate::discover::discover_embedded_repo_roots_with;
use crate::discover::include_static_roots;
use crate::discover::list_git_ignored_directories;
use crate::discover::optional_rules;
use crate::discover::ScanConfig;
use crate::discover::ScopeIgnore;
use ccvcslib::Vcs;

/// The body of `build_scope_ignore`, asking `vcs` for the embedded roots (when `embedded_roots` is `None`), each
/// repo's rule files and the ignored folders.
pub(in crate::discover) fn build_scope_ignore_with(
    vcs: &dyn Vcs,
    root: &Path,
    config: &ScanConfig,
    embedded_roots: Option<&[String]>,
) -> ScopeIgnore {
    let roots = embedded_roots.map_or_else(|| discover_embedded_repo_roots_with(vcs, root, config), <[String]>::to_vec);
    let mut embedded: Vec<(String, _)> =
        roots.into_iter().map(|rel| (rel.clone(), build_default_ignore_with(vcs, &root.join(&rel)))).collect();
    // Longest root first: a path in a nested embedded repo takes the innermost repo's rules.
    embedded.sort_by_key(|(rel, _)| std::cmp::Reverse(rel.len()));
    let include = optional_rules(&config.include);
    let include_roots = if include.is_some() { include_static_roots(&config.include) } else { Vec::new() };
    ScopeIgnore {
        root_matcher: build_default_ignore_with(vcs, root),
        embedded,
        defaults: defaults_only_ignore(),
        exclude: optional_rules(&config.exclude),
        include,
        include_roots,
        git_ignored_dirs: list_git_ignored_directories(vcs, root).into_iter().collect(),
    }
}
