//! Ignore matching: gitignore-syntax rules matched as the fork's npm `ignore` matcher matches them, the
//! built-in defaults, a repo's root ignore sources, the build-output rule below `src/`, and the workspace scope.

mod build_default_ignore;
mod build_output_folder_under_src;
mod build_scope_ignore;
mod default_ignore;
mod default_ignore_ignores;
mod default_ignore_patterns;
mod defaults_only_ignore;
mod gitignore_rules;
mod gitignore_rules_ancestor_ignored;
mod gitignore_rules_from_lines;
mod gitignore_rules_ignores;
mod gitignore_rules_unignores;
mod jvm_build_package_dirs;
mod optional_rules;
mod read_git_exclude_extra_patterns;
mod read_gitignore_patterns;
mod scope_ignore;
mod scope_ignore_ignores;

pub use build_default_ignore::build_default_ignore;
pub(in crate::extract::discover) use build_output_folder_under_src::build_output_folder_under_src;
pub use build_scope_ignore::build_scope_ignore;
pub use default_ignore::DefaultIgnore;
pub(in crate::extract::discover) use default_ignore_patterns::default_ignore_patterns;
pub(in crate::extract::discover) use defaults_only_ignore::defaults_only_ignore;
pub(in crate::extract::discover) use gitignore_rules::GitignoreRules;
pub(in crate::extract::discover) use jvm_build_package_dirs::JVM_BUILD_PACKAGE_DIRS;
pub(in crate::extract::discover) use optional_rules::optional_rules;
pub(in crate::extract::discover) use read_git_exclude_extra_patterns::read_git_exclude_extra_patterns;
pub(in crate::extract::discover) use read_gitignore_patterns::read_gitignore_patterns;
pub use scope_ignore::ScopeIgnore;

#[cfg(test)]
mod build_default_ignore_tests;
#[cfg(test)]
mod build_output_folder_under_src_tests;
#[cfg(test)]
mod build_scope_ignore_tests;
#[cfg(test)]
mod default_ignore_tests;
#[cfg(test)]
mod default_ignore_ignores_tests;
#[cfg(test)]
mod default_ignore_patterns_tests;
#[cfg(test)]
mod defaults_only_ignore_tests;
#[cfg(test)]
mod gitignore_rules_tests;
#[cfg(test)]
mod gitignore_rules_ancestor_ignored_tests;
#[cfg(test)]
mod gitignore_rules_from_lines_tests;
#[cfg(test)]
mod gitignore_rules_ignores_tests;
#[cfg(test)]
mod gitignore_rules_unignores_tests;
#[cfg(test)]
mod jvm_build_package_dirs_tests;
#[cfg(test)]
mod optional_rules_tests;
#[cfg(test)]
mod read_git_exclude_extra_patterns_tests;
#[cfg(test)]
mod read_gitignore_patterns_tests;
#[cfg(test)]
mod scope_ignore_tests;
#[cfg(test)]
mod scope_ignore_ignores_tests;
