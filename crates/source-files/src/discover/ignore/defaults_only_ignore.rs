//! `defaults_only_ignore`: the built-in defaults with no repo's own rules.

use crate::discover::default_ignore_patterns;
use ::shared::GitignoreRules;
use crate::discover::DefaultIgnore;

/// The fork's `defaultsOnlyIgnore`: used wherever a parent repo's ignore rules must not apply, such as inside
/// embedded child repos, whose own `git ls-files` already applied theirs. Build output below `src/` is dropped
/// whatever the type, since there are no project rules to re-include it.
pub(in crate::extract::discover) fn defaults_only_ignore() -> DefaultIgnore {
    DefaultIgnore { rules: GitignoreRules::from_lines(&default_ignore_patterns()), project_rules: None }
}
