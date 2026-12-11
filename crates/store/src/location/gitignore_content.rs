//! `GITIGNORE_CONTENT`: the generated ignore file written into a project's data folder.
//! No sibling test: the value is pinned by `ensure_gitignore_tests.rs`, which compares the written file with a
//! hand-written literal (`writes_the_exact_supplied_default_and_upgrades_generated_variants`).

/// A bare `*` ignores everything in the data folder, this file included, so the folder never shows in git.
pub const GITIGNORE_CONTENT: &str = "# Ting data files — local to each machine, not for committing; `*` ignores this folder, this file included.\n*\n";
