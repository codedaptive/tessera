//! extract-preparse's modules from the extract lane.

mod ident_end;
mod literal_close;
mod matching;
mod skip_blank;
mod skip_blank_and_comments;
pub(crate) use ident_end::ident_end;
pub(crate) use literal_close::literal_close;
pub(crate) use matching::matching;
pub(crate) use skip_blank::skip_blank;
pub(crate) use skip_blank_and_comments::skip_blank_and_comments;
#[cfg(test)]
mod ident_end_tests;
#[cfg(test)]
mod literal_close_tests;
#[cfg(test)]
mod matching_tests;
#[cfg(test)]
mod skip_blank_and_comments_tests;
#[cfg(test)]
mod skip_blank_tests;
