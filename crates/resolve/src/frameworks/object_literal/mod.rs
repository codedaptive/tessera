//! Object-literal text helpers shared by framework resolvers and synthesis: bracket matching and string skipping
//! (4fdda779 frameworks/object-literal.ts).

mod match_bracket;
mod skip_string;

pub(crate) use match_bracket::match_bracket;
pub(crate) use skip_string::skip_string;

#[cfg(test)]
mod match_bracket_tests;
#[cfg(test)]
mod skip_string_tests;
