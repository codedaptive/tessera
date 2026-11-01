//! `RustTargetPaths`: the target roots a manifest gives a `path` of their own.

/// `[lib] path = "…"` and each `[[bin]] path = "…"` of a manifest, as written: relative to its directory, with `/`.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct RustTargetPaths {
    pub lib: Option<String>,
    pub bins: Vec<String>,
}
