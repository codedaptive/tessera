//! The hidden `prompt-hook` command (fork `codegraph.ts` :1694 at `4fdda779`): Claude Code's `UserPromptSubmit`
//! hook, which front-loads `codegraph_explore` context for a structural prompt. Hidden from the command list, as in
//! the fork.
//!
//! Not ported from the fork's hook:
//! - the MEDIUM tier's segment matching (S-150): prose words matched to indexed symbol-name segments
//!   (`getSegmentMatches`), restored by `server-cli-prompt-hook-middle-tier`. Its vocab heal
//!   (`healSegmentVocabIfEmpty`) is ported and runs under the index lock; after it, a prose-only prompt that reaches
//!   an index to explore is silent (at a workspace root with several indexed sub-projects and none named, it still
//!   gets the sub-project nudge);
//! - the gate telemetry counters (`recordUsage('cli_command', 'prompt-hook-gate-…')`);
//! - `isStructuralPrompt`, which the hook does not call.
//!
//! The fork returns at once when stdin is a terminal (`codegraph.ts` :1701). That check is the caller's: it passes
//! an empty reader then, which ends the hook silently.

mod context_nudge;
mod frontload;
mod heal_segment_vocab_under_lock;
mod hook_answer;
mod hook_engine;
mod hook_index;
mod index_engine;
mod indexed_hook_index;
mod payload_text;
mod prompt_hook_command;
mod prompt_hook_help;
mod prompt_text;
mod run_prompt_hook;
mod structural_context;
mod take_index_lock;
pub use prompt_hook_command::prompt_hook_command;

#[cfg(test)]
mod context_nudge_tests;
#[cfg(test)]
mod heal_segment_vocab_under_lock_tests;
#[cfg(test)]
mod take_index_lock_tests;
#[cfg(test)]
mod index_engine_tests;
#[cfg(test)]
mod indexed_hook_index_tests;
#[cfg(test)]
mod payload_text_tests;
#[cfg(test)]
mod prompt_hook_command_tests;
#[cfg(test)]
mod prompt_hook_help_tests;
#[cfg(test)]
mod run_prompt_hook_tests;
#[cfg(test)]
mod structural_context_tests;
