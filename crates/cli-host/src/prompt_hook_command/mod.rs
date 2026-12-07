//! The hidden `prompt-hook` command (fork `codegraph.ts` :1694 at `4fdda779`): Claude Code's `UserPromptSubmit`
//! hook, which front-loads CodeGraph context for a prompt about indexed code. Hidden from the command list, as in
//! the fork.
//!
//! It has the fork's two tiers: a structural keyword, or a code-shaped token the index holds, gets the explore answer
//! (HIGH); any other prompt whose prose words match indexed symbol-name segments gets a list of those symbols
//! (MEDIUM, `getSegmentMatches`), once a read finds the segment vocab non-empty. The hook takes no lock and writes
//! nothing. On an index whose vocab is empty it stays silent, where the fork heals the vocab
//! (`healSegmentVocabIfEmpty`): no command writes the index itself (spec rule 40); the builder's sync fills it.
//!
//! Not ported from the fork's hook:
//! - the gate telemetry counters (`recordUsage('cli_command', 'prompt-hook-gate-…')`);
//! - `isStructuralPrompt`, which the hook does not call.
//!
//! The fork returns at once when stdin is a terminal (`codegraph.ts` :1701). That check is the caller's: it passes
//! an empty reader then, which ends the hook silently.

mod context_nudge;
mod front_load;
mod frontload;
mod gate;
mod hook_answer;
mod hook_engine;
mod hook_index;
mod index_engine;
mod indexed_hook_index;
mod other_projects;
mod payload_text;
mod prompt_hook_command;
mod prompt_hook_help;
mod prompt_text;
mod run_prompt_hook;
mod segment_context;
mod structural_context;
pub use prompt_hook_command::prompt_hook_command;

#[cfg(test)]
mod context_nudge_tests;
#[cfg(test)]
mod front_load_tests;
#[cfg(test)]
mod index_engine_tests;
#[cfg(test)]
mod indexed_hook_index_tests;
#[cfg(test)]
mod other_projects_tests;
#[cfg(test)]
mod payload_text_tests;
#[cfg(test)]
mod prompt_hook_command_tests;
#[cfg(test)]
mod prompt_hook_help_tests;
#[cfg(test)]
mod run_prompt_hook_tests;
#[cfg(test)]
mod segment_context_tests;
#[cfg(test)]
mod structural_context_tests;
