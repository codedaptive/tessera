//! The package a Go file declares: the fork's go-package.ts. Usually its directory's name, but not always (a
//! module's root package, a `v2/` directory), so a lookup reads the `package` clause when it needs it.

mod go_package_clause;
mod go_package_reader;
mod go_package_reader_new;
mod go_package_reader_package_of;
mod path_within_root;

pub use go_package_clause::go_package_clause;
pub use go_package_reader::GoPackageReader;

#[cfg(test)]
mod go_package_clause_tests;
#[cfg(test)]
mod go_package_reader_new_tests;
#[cfg(test)]
mod go_package_reader_package_of_tests;
#[cfg(test)]
mod path_within_root_tests;
