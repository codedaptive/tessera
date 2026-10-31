//! Lexing pieces both of the fork's C++ scanners use (`cpp-brace-scopes.ts` and `cpp-macro-methods.ts`): comments
//! and raw strings, on a `js_view` with UTF-16 offsets (searching is `js::index_of`).

mod block_comment_end;
mod is_raw_string_prefix;
mod line_comment_end;
mod raw_string_end;

pub(crate) use block_comment_end::block_comment_end;
pub(crate) use is_raw_string_prefix::is_raw_string_prefix;
pub(crate) use line_comment_end::line_comment_end;
pub(crate) use raw_string_end::raw_string_end;

#[cfg(test)]
mod block_comment_end_tests;
#[cfg(test)]
mod is_raw_string_prefix_tests;
#[cfg(test)]
mod line_comment_end_tests;
#[cfg(test)]
mod raw_string_end_tests;
