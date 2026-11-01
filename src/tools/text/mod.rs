//! Text helpers the tools' answers share: how the fork orders and formats what they print.

mod iso_utc;
mod locale_compare;
mod megabytes_fixed_two;
mod truncate_output;

pub use iso_utc::iso_utc;
pub use locale_compare::locale_compare;
pub use megabytes_fixed_two::megabytes_fixed_two;
pub use truncate_output::truncate_output;

#[cfg(test)]
mod iso_utc_tests;
#[cfg(test)]
mod locale_compare_tests;
#[cfg(test)]
mod megabytes_fixed_two_tests;
#[cfg(test)]
mod truncate_output_tests;
