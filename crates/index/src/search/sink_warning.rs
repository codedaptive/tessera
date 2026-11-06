//! `sink_warning`: the warning a failed search sidecar call leaves in a result.

/// How every sidecar warning starts, so `is_sink_warning` can tell one from a result's other warnings.
pub(super) const SINK_WARNING_PREFIX: &str = "search sidecar: ";

/// The result warning for `step` (the call or the store read that failed) ending with `err`. It says what the failure
/// means for a reader, the sidecar behind the index, without promising when that ends: the builder discards a sidecar
/// a failed call left behind and the next open rebuilds it, but a discard or an open that fails too leaves it behind
/// until a later open or a full index.
pub(in crate::sync) fn sink_warning(step: &str, err: &str) -> String {
    format!("{SINK_WARNING_PREFIX}{step} failed ({err}); search can miss recent changes until the sidecar is rebuilt")
}
