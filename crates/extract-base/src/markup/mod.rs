//! extract-base's modules from the extract lane.

pub mod bare_ref;
pub mod contains_edge;
pub mod markup_file_node;
pub mod markup_node;
pub mod now_ms;
pub use bare_ref::bare_ref;
pub use contains_edge::contains_edge;
pub use markup_file_node::markup_file_node;
pub use markup_node::markup_node;
pub use now_ms::now_ms;
#[cfg(test)]
mod bare_ref_tests;
#[cfg(test)]
mod contains_edge_tests;
#[cfg(test)]
mod markup_file_node_tests;
#[cfg(test)]
mod markup_node_tests;
#[cfg(test)]
mod now_ms_tests;
