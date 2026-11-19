//! JavaScript text helpers shared by framework resolvers and synthesis: bracket matching, string skipping,
//! the objects written in a span (`top_level_objects`) and an object literal's own fields (`read_fields`), all from
//! 4fdda779 frameworks/object-literal.ts, and JavaScript whitespace (4fdda779 name-matcher.ts).

mod is_js_space;
mod match_bracket;
mod object_field;
mod read_fields;
mod skip_js_space;
mod skip_string;
mod top_level_objects;

pub(crate) use is_js_space::is_js_space;
pub(crate) use match_bracket::match_bracket;
pub(crate) use read_fields::read_fields;
pub(crate) use skip_js_space::skip_js_space;
pub(crate) use skip_string::skip_string;
pub(crate) use top_level_objects::top_level_objects;

#[cfg(test)]
mod is_js_space_tests;
#[cfg(test)]
mod match_bracket_tests;
#[cfg(test)]
mod skip_js_space_tests;
#[cfg(test)]
mod skip_string_tests;
#[cfg(test)]
mod top_level_objects_tests;
#[cfg(test)]
mod read_fields_tests;
#[cfg(test)]
mod object_field_tests;
