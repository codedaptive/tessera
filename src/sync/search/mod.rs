//! Search: where the builder calls the search sidecar (design note `search-core-design.md`, "Writer = the
//! builder"). The tools lane writes the sidecar (`SearchWriter`); this module owns the call sites: the `SearchSink`
//! seam it is called through, a no-op and a recording sink, and the three call points (a full index's rebuild, a
//! sync batch, an index's discard).

mod discard_index;
mod no_search_sink;
mod notify_search;
mod rebuild_search;
mod recording_search_sink;
mod search_sink;
mod sink_call;
mod sink_warning;

pub use discard_index::discard_index;
pub use no_search_sink::NoSearchSink;
pub(in crate::sync) use notify_search::notify_search;
pub(in crate::sync) use rebuild_search::rebuild_search;
pub use recording_search_sink::RecordingSearchSink;
pub use search_sink::SearchSink;
pub use sink_call::SinkCall;

#[cfg(test)]
mod search_test_support;

#[cfg(test)]
mod discard_index_tests;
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
