//! Writing one column with the fork's conventions (`src/db/queries.ts`, its insert statements), one function per
//! file. Shared by the `*_to_columns` functions.

mod coordinate;
mod flag;
mod integer;
mod json;
mod optional_text;
mod text;
pub(in crate::row) use coordinate::coordinate;
pub(in crate::row) use flag::flag;
pub(in crate::row) use integer::integer;
pub(in crate::row) use json::json;
pub(in crate::row) use optional_text::optional_text;
pub(in crate::row) use text::text;
#[cfg(test)]
mod coordinate_tests;
#[cfg(test)]
mod flag_tests;
#[cfg(test)]
mod integer_tests;
#[cfg(test)]
mod json_tests;
#[cfg(test)]
mod optional_text_tests;
#[cfg(test)]
mod text_tests;
