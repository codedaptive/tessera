//! Helpers porting the fork's `src/extraction/razor-script.ts`.

mod blank_control;
mod blank_razor;
mod blank_razor_comments;
mod blank_razor_in_script;
mod blank_span;
mod closing_text;
mod is_javascript_block;
mod keep_emitted_script;
mod past_bracket;
mod past_expression;
mod skip_csharp_string;

pub(crate) use blank_razor_comments::blank_razor_comments;
pub(crate) use blank_razor_in_script::blank_razor_in_script;
pub(crate) use is_javascript_block::is_javascript_block;

#[cfg(test)]
mod blank_control_tests;
#[cfg(test)]
mod blank_razor_comments_tests;
#[cfg(test)]
mod blank_razor_in_script_tests;
#[cfg(test)]
mod blank_razor_tests;
#[cfg(test)]
mod blank_span_tests;
#[cfg(test)]
mod closing_text_tests;
#[cfg(test)]
mod is_javascript_block_tests;
#[cfg(test)]
mod keep_emitted_script_tests;
#[cfg(test)]
mod past_bracket_tests;
#[cfg(test)]
mod past_expression_tests;
#[cfg(test)]
mod skip_csharp_string_tests;
