//! index's modules from the sync lane.

mod check_search;
mod discard_index;
mod is_sink_warning;
mod no_search_sink;
mod notify_search;
mod rebuild_search;
mod recording_search_sink;
mod sink_call;
mod sink_warning;
mod stamp_batch;
mod stamp_search;
mod store_nodes;
pub(crate) use check_search::check_search;
pub use discard_index::discard_index;
pub(in crate::sync) use is_sink_warning::is_sink_warning;
pub use no_search_sink::NoSearchSink;
pub(in crate::sync) use notify_search::notify_search;
pub(in crate::sync) use rebuild_search::rebuild_search;
pub use recording_search_sink::RecordingSearchSink;
pub use sink_call::SinkCall;
pub(crate) use sink_warning::sink_warning;
pub(crate) use stamp_batch::stamp_batch;
pub use store_nodes::store_nodes;
#[cfg(test)]
mod search_test_support;
#[cfg(test)]
mod check_search_tests;
#[cfg(test)]
mod discard_index_tests;
#[cfg(test)]
mod is_sink_warning_tests;
#[cfg(test)]
mod no_search_sink_tests;
#[cfg(test)]
mod notify_search_tests;
#[cfg(test)]
mod rebuild_search_tests;
#[cfg(test)]
mod recording_search_sink_tests;
#[cfg(test)]
mod sink_warning_tests;
#[cfg(test)]
mod stamp_batch_tests;
#[cfg(test)]
mod stamp_search_tests;
#[cfg(test)]
mod store_nodes_tests;
