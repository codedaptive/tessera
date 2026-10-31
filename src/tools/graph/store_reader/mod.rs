//! The graph read from the index database: `StoreGraph`, a `GraphReader` over a `crate::store::Store` opened as a
//! reader. The algorithms in `graph` read it as they read `reader::InMemoryGraph`, with the same results.

mod batch_order;
mod cross_file_paths;
mod store_graph;
mod store_graph_open;
mod store_graph_reader;
mod store_graph_settle;
mod store_graph_take_error;

pub use store_graph::StoreGraph;

#[cfg(test)]
mod batch_order_tests;
#[cfg(test)]
mod cross_file_paths_tests;
#[cfg(test)]
mod store_graph_open_tests;
#[cfg(test)]
mod store_graph_reader_tests;
#[cfg(test)]
mod store_graph_settle_tests;
#[cfg(test)]
mod store_graph_take_error_tests;
#[cfg(test)]
mod test_index;
