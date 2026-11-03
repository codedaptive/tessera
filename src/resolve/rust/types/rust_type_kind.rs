//! `RustTypeKind`: what a written type permits method lookup to know.

#[derive(Debug, Clone)]
pub(crate) enum RustTypeKind {
    Named {
        name: String,
        path: Vec<String>,
        args: String,
    },
    Traits(Vec<String>),
    Outside(String),
    Unread,
}
