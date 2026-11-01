//! `sink_warning`: the warning a failed search sidecar call leaves in a result.

/// The result warning for `step` (the call or the store read that failed) ending with `err`. It says what happens
/// next, so the reader of a result knows the failure is not lasting.
pub(super) fn sink_warning(step: &str, err: &str) -> String {
    format!("search sidecar: {step} failed ({err}); the sidecar is rebuilt at the next startup")
}
