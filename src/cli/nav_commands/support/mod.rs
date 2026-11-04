//! Shared parsing, numbers and diagnostics for navigation commands.

mod js_number_text;
mod js_parse_int;
mod js_slice_end;
mod nav_args;
mod nav_command_help;
mod nav_error;
mod open_nav_project;
mod parse_nav_args;
mod strip_color_flags;

#[allow(unused_imports)]
pub(crate) use js_number_text::js_number_text;
pub(crate) use js_parse_int::js_parse_int;
pub(crate) use js_slice_end::js_slice_end;
pub(crate) use nav_args::NavArgs;
pub(crate) use nav_command_help::nav_command_help;
pub(crate) use nav_error::nav_error;
pub(crate) use open_nav_project::open_nav_project;
pub(crate) use parse_nav_args::parse_nav_args;
pub(crate) use strip_color_flags::strip_color_flags;

#[cfg(test)]
mod js_number_text_tests;
#[cfg(test)]
mod js_parse_int_tests;
#[cfg(test)]
mod js_slice_end_tests;
#[cfg(test)]
mod nav_args_tests;
#[cfg(test)]
mod nav_command_help_tests;
#[cfg(test)]
mod nav_error_tests;
#[cfg(test)]
mod open_nav_project_tests;
#[cfg(test)]
mod parse_nav_args_tests;
#[cfg(test)]
mod strip_color_flags_tests;
