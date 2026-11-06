//! resolve-base's modules from the resolve lane.

mod dir_of;
mod escapes_root;
mod join_path;
pub mod normalize_path;
pub use dir_of::dir_of;
pub use escapes_root::escapes_root;
pub use join_path::join_path;
pub use normalize_path::normalize_path;
#[cfg(test)]
mod dir_of_tests;
#[cfg(test)]
mod escapes_root_tests;
#[cfg(test)]
mod join_path_tests;
#[cfg(test)]
mod normalize_path_tests;
