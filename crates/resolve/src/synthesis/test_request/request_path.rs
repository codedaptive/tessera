//! `RequestPath`: a test URL as route segments and as shown (fork 4fdda779, tier-synthesizer.ts:1044).

/// A test URL as route segments, holes as `*`, and as the edge's `href` shows it, holes as `${…}`.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct RequestPath {
    /// The non-empty `/`-separated segments; a segment holding a HOLE is `*`.
    pub(super) segs: Vec<String>,
    /// `/` and the segments, `*` shown as `${…}`.
    pub(super) display: String,
}
