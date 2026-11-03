//! Text helpers the tools' answers share: how the fork orders and formats what they print.

mod follow_up_name;
pub use follow_up_name::follow_up_name;
#[cfg(test)]
mod follow_up_name_tests;

mod locale_compare;
mod megabytes_fixed_two;
mod truncate_output;
mod number_source_lines;
pub use number_source_lines::number_source_lines;
#[cfg(test)]
mod number_source_lines_tests;

pub use locale_compare::locale_compare;
pub use megabytes_fixed_two::megabytes_fixed_two;
pub use truncate_output::truncate_output;

#[cfg(test)]
mod locale_compare_tests;
#[cfg(test)]
mod megabytes_fixed_two_tests;
#[cfg(test)]
mod truncate_output_tests;
