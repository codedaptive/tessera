//! graph's modules from the tools lane.

mod go_package_clause;
mod go_package_reader;
mod go_package_reader_new;
mod go_package_reader_package_of;
pub use go_package_clause::go_package_clause;
pub use go_package_reader::GoPackageReader;
#[cfg(test)]
mod go_package_clause_tests;
#[cfg(test)]
mod go_package_reader_new_tests;
#[cfg(test)]
mod go_package_reader_package_of_tests;
