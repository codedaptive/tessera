//! Path helpers that never touch the filesystem. Every path is `/`-separated and relative to the project root, which
//! is `""`, except in `lexical_normalize`, which takes a native `&Path`, and `node_relative`, which takes the
//! component texts of two absolute paths.

mod dir_of;
mod escapes_root;
mod join_path;
mod lexical_normalize;
mod node_is_absolute;
mod node_relative;
pub mod normalize_path;
pub use dir_of::dir_of;
pub use escapes_root::escapes_root;
pub use join_path::join_path;
pub use lexical_normalize::lexical_normalize;
pub(crate) use node_is_absolute::node_is_absolute;
pub use node_relative::node_relative;
pub use normalize_path::normalize_path;
#[cfg(test)]
mod dir_of_tests;
#[cfg(test)]
mod escapes_root_tests;
#[cfg(test)]
mod join_path_tests;
#[cfg(test)]
mod lexical_normalize_tests;
#[cfg(test)]
mod node_is_absolute_tests;
#[cfg(test)]
mod node_relative_tests;
#[cfg(test)]
mod normalize_path_tests;
