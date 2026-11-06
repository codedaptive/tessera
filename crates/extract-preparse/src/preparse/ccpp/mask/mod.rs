//! What the C and C++ passes match on: the source with raw strings masked (`RawStrings`), with comments and
//! literals masked (`mask_comments_and_literals`, `mask_cpp_code`), and the spans a pass blanks.

mod blank_spans;
mod cpp_lexemes;
mod literal_end;
mod mask_comments_and_literals;
mod mask_cpp_code;
mod push_run_tokens;
mod raw_strings;
mod raw_strings_mask;
mod raw_strings_restore;

pub(crate) use blank_spans::blank_spans;
pub(crate) use cpp_lexemes::cpp_lexemes;
pub(crate) use literal_end::literal_end;
pub(crate) use mask_comments_and_literals::mask_comments_and_literals;
pub(crate) use mask_cpp_code::mask_cpp_code;
pub(crate) use push_run_tokens::push_run_tokens;
pub(crate) use raw_strings::RawStrings;

#[cfg(test)]
mod blank_spans_tests;
#[cfg(test)]
mod cpp_lexemes_tests;
#[cfg(test)]
mod literal_end_tests;
#[cfg(test)]
mod mask_comments_and_literals_tests;
#[cfg(test)]
mod mask_cpp_code_tests;
#[cfg(test)]
mod push_run_tokens_tests;
#[cfg(test)]
mod raw_strings_mask_tests;
#[cfg(test)]
mod raw_strings_restore_tests;
#[cfg(test)]
mod raw_strings_tests;
