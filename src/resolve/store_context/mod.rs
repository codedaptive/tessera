//! `StoreContext`: the `ResolutionContext` over the index database (`crate::store`) and the project root on disk.

mod list_subdirectories;
mod store_context;
mod store_context_disk_path;
mod store_context_keep;
mod store_context_new;
mod store_context_resolution;
mod store_context_take_error;

pub use store_context::StoreContext;

#[cfg(test)]
mod list_subdirectories_tests;
#[cfg(test)]
mod store_context_disk_path_tests;
#[cfg(test)]
mod store_context_keep_tests;
#[cfg(test)]
mod store_context_new_tests;
#[cfg(test)]
mod store_context_resolution_tests;
#[cfg(test)]
mod store_context_take_error_tests;
