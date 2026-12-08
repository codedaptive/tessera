//! `LayerReadiness`: whether a reader may answer from a root's index stack.
//!
//! Proven by the tests `zit_reader_over_a_marked_overlay_asks_the_builder_then_reads_current` and
//! `zit_reader_with_no_builder_reports_not_current` (crates/tessera/tests/sync/overlay_wire.rs).

/// What `BuilderClient::layer_ready` finds of a root.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LayerReadiness {
    /// The root is not registered as a layer over a base: it opens as an index of its own.
    NotALayer,
    /// The root is a layer whose overlay is current over its base: the stack can answer.
    Current,
    /// The root is a layer whose overlay is not current and the builder did not bring it up to date; the message
    /// says why. The stack must not answer.
    NotCurrent(String),
}
