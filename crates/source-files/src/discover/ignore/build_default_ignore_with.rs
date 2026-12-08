//! `build_default_ignore_with`: the matcher every scan of a repo root starts from, with a given `Vcs`.

use std::path::Path;

use crate::discover::default_ignore_patterns;
use ::shared::GitignoreRules;
use crate::discover::read_git_exclude_extra_patterns;
use crate::discover::read_gitignore_patterns;
use crate::discover::DefaultIgnore;
use ccvcslib::Vcs;

/// The body of `build_default_ignore`, asking `vcs` for the rule files beyond the root `.gitignore`.
pub(in crate::discover) fn build_default_ignore_with(vcs: &dyn Vcs, root: &Path) -> DefaultIgnore {
    let mut project = Vec::new();
    let root_gitignore = root.join(".gitignore");
    if root_gitignore.exists() {
        project.extend(read_gitignore_patterns(&root_gitignore));
    }
    project.extend(read_git_exclude_extra_patterns(vcs, root));
    let mut all = default_ignore_patterns();
    all.extend(project.iter().cloned());
    DefaultIgnore { rules: GitignoreRules::from_lines(&all), project_rules: Some(GitignoreRules::from_lines(&project)) }
}
