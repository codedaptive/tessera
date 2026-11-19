//! `VueLayout`: the component a route entry names (fork frameworks/vue-router.ts:89-92).

/// A component by name (an identifier, or the file-name tail of a lazy import) and, for a lazy import, the
/// specifier it imports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct VueLayout {
    pub(super) component: String,
    pub(super) spec: Option<String>,
}
