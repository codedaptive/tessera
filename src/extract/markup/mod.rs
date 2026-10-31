//! The pieces every hand-written markup extractor shares (the SFC and Razor extractors, MyBatis and Liquid): the
//! nodes, edges and references they build the way the fork's object literals do, and the `Date.now()` stamp.
//! Crate-internal.

mod bare_ref;
mod contains_edge;
mod markup_file_node;
mod markup_node;
mod now_ms;

pub(crate) use bare_ref::bare_ref;
pub(crate) use contains_edge::contains_edge;
pub(crate) use markup_file_node::markup_file_node;
pub(crate) use markup_node::markup_node;
pub(crate) use now_ms::now_ms;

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
