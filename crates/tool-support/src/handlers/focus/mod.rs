//! Call-local session focus: translate repo-relative entries, filter finding tools, and partition impact tools.

mod focus_prefixes_for_index;
pub mod focus_prefixes_of_call;
pub mod in_focus;
pub mod scope_property;
pub use scope_property::scope_property;
pub mod nothing_in_focus_text;
#[cfg(test)]
mod scope_property_tests;
mod session_focus_arg;
pub mod split_by_focus;
pub(crate) use focus_prefixes_for_index::focus_prefixes_for_index;
pub use focus_prefixes_of_call::focus_prefixes_of_call;
pub use in_focus::in_focus;
pub use nothing_in_focus_text::nothing_in_focus_text;
pub use session_focus_arg::SESSION_FOCUS_ARG;
pub use split_by_focus::split_by_focus;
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
