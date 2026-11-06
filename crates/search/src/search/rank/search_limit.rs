//! The caller's limit representation for `searchNodes` (queries.ts:1777-1778).

/// A Rust count or the fork's uncoerced JavaScript number.
#[derive(Clone, Copy)]
pub(crate) enum SearchLimit {
    Count(usize),
    Js(f64),
}
