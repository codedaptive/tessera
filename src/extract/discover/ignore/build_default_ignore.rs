//! `build_default_ignore`: the matcher every scan of a repo root starts from.

use std::path::Path;

use crate::extract::discover::default_ignore_patterns;
use crate::extract::discover::GitignoreRules;
use crate::extract::discover::read_git_exclude_extra_patterns;
use crate::extract::discover::read_gitignore_patterns;
use crate::extract::discover::DefaultIgnore;

/// The fork's `buildDefaultIgnore`: the built-in defaults, then the root `.gitignore`, `.git/info/exclude` and
/// `core.excludesFile` of `root`, so a negation there (`!vendor/`) overrides a default and the scope matches
/// `git ls-files --exclude-standard`. Used by both enumeration paths, so the defaults apply with or without git and
/// to tracked files too.
pub fn build_default_ignore(root: &Path) -> DefaultIgnore {
    let mut project = Vec::new();
    let root_gitignore = root.join(".gitignore");
    if root_gitignore.exists() {
        project.extend(read_gitignore_patterns(&root_gitignore));
    }
    project.extend(read_git_exclude_extra_patterns(root));
    let mut all = default_ignore_patterns();
    all.extend(project.iter().cloned());
    DefaultIgnore { rules: GitignoreRules::from_lines(&all), project_rules: Some(GitignoreRules::from_lines(&project)) }
}
