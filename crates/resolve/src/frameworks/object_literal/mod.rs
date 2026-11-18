//! JavaScript text helpers shared by framework resolvers and synthesis: bracket matching and string skipping
//! (4fdda779 frameworks/object-literal.ts), and JavaScript whitespace (4fdda779 name-matcher.ts).

mod is_js_space;
mod match_bracket;
mod skip_js_space;
mod skip_string;

pub(crate) use is_js_space::is_js_space;
pub(crate) use match_bracket::match_bracket;
pub(crate) use skip_js_space::skip_js_space;
pub(crate) use skip_string::skip_string;

#[cfg(test)]
mod is_js_space_tests;
#[cfg(test)]
mod match_bracket_tests;
#[cfg(test)]
mod skip_js_space_tests;
#[cfg(test)]
mod skip_string_tests;
