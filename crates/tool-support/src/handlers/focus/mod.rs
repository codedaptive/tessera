//! Call-local session focus: translate repo-relative entries, filter finding tools, and partition impact tools.

mod focus_prefixes_for_index;
mod focus_prefixes_of_call;
mod in_focus;
mod scope_property;
pub(crate) use scope_property::scope_property;
mod nothing_in_focus_text;
#[cfg(test)]
mod scope_property_tests;
mod session_focus_arg;
mod split_by_focus;

pub(crate) use focus_prefixes_for_index::focus_prefixes_for_index;
pub(crate) use focus_prefixes_of_call::focus_prefixes_of_call;
pub(crate) use in_focus::in_focus;
pub(crate) use nothing_in_focus_text::nothing_in_focus_text;
pub(crate) use session_focus_arg::SESSION_FOCUS_ARG;
pub(crate) use split_by_focus::split_by_focus;

#[cfg(test)]
mod focus_prefixes_for_index_tests;
#[cfg(test)]
mod focus_prefixes_of_call_tests;
#[cfg(test)]
mod in_focus_tests;
#[cfg(test)]
mod nothing_in_focus_text_tests;
#[cfg(test)]
mod split_by_focus_tests;
