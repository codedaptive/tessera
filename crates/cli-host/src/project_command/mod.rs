//! The `project` command: lists, seeds, registers, pins, unpins and unregisters the roots in the project registry (fork
//! `src/extensions/host/extension.ts:35-72` for the registration and `src/extensions/host/worktree-lifecycle/cli.ts:1-129`
//! for the actions, at `4fdda779`; `seed` follows the fork's later `cli.ts:97-155`). `seed` gives a worktree an index
//! copied from its nearest indexed sibling, through a builder's seed job. `register` (spec rule 11, this binary's own)
//! registers a folder as given over a base, an overlay unless `--kind index`, and never pins it; it goes through the
//! machine server's builder, which checks the base, reaching or starting the server. `pin` sets the
//! record's pinned bit, which the fork's server honours by never idle-releasing the root from its project cache;
//! nothing in this tree reads the bit yet. `remove` only unregisters a root and deletes no file.
//!
//! Not ported: Commander's "(Did you mean ...?)" line after an unknown command or option.

mod format_project_list;
mod parse_project_args;
mod project_args;
mod project_command;
mod project_common_dir;
mod print_seed_outcome;
mod project_help;
mod run_project_list;
mod run_project_pin;
mod run_project_register;
mod run_project_remove;
mod run_project_seed;
mod run_project_unpin;
pub use project_command::project_command;

#[cfg(test)]
mod format_project_list_tests;
#[cfg(test)]
mod parse_project_args_tests;
#[cfg(test)]
mod print_seed_outcome_tests;
#[cfg(test)]
mod project_command_tests;
#[cfg(test)]
mod project_common_dir_tests;
#[cfg(test)]
mod project_help_tests;
#[cfg(test)]
mod run_project_list_tests;
#[cfg(test)]
mod run_project_pin_tests;
#[cfg(test)]
mod run_project_remove_tests;
#[cfg(test)]
mod run_project_seed_tests;
#[cfg(test)]
mod run_project_unpin_tests;
