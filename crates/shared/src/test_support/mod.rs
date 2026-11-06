//! Helpers for tests in every lane, in the library so integration tests (`tests/<lane>`, separate crates) can use them
//! too. Hidden from the docs; nothing in production code calls them.

mod temp_dir;

pub use temp_dir::TempDir;

#[cfg(test)]
mod temp_dir_tests;
