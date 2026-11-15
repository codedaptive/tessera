//! The prompt text tests the hook gates on (fork `directory.ts` at `4fdda779`).
//! `isStructuralPrompt` is not ported because the hook does not call it.

// Nothing calls these helpers until the prompt-hook command itself is wired to them; drop both lines then.
#![allow(unused_imports)]
#![cfg_attr(not(test), allow(dead_code))]

mod cap_prompt_hook_injection;
mod claude_code_inline_hook_output_limit;
mod extract_code_tokens;
mod has_structural_keyword;
mod is_agent_message;
mod is_cross_session_message;
mod is_task_notification;
mod prompt_hook_injection_max;
mod strip_system_reminders;
mod structural_stems;
mod structural_unsegmented;
mod structural_words;

pub(crate) use cap_prompt_hook_injection::cap_prompt_hook_injection;
pub(crate) use claude_code_inline_hook_output_limit::CLAUDE_CODE_INLINE_HOOK_OUTPUT_LIMIT;
pub(crate) use extract_code_tokens::extract_code_tokens;
pub(crate) use has_structural_keyword::has_structural_keyword;
pub(crate) use is_agent_message::is_agent_message;
pub(crate) use is_cross_session_message::is_cross_session_message;
pub(crate) use is_task_notification::is_task_notification;
pub(crate) use prompt_hook_injection_max::PROMPT_HOOK_INJECTION_MAX;
pub(crate) use strip_system_reminders::strip_system_reminders;

#[cfg(test)]
mod cap_prompt_hook_injection_tests;
#[cfg(test)]
mod extract_code_tokens_tests;
#[cfg(test)]
mod has_structural_keyword_tests;
#[cfg(test)]
mod is_agent_message_tests;
#[cfg(test)]
mod is_cross_session_message_tests;
#[cfg(test)]
mod is_task_notification_tests;
#[cfg(test)]
mod strip_system_reminders_tests;
