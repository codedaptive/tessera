//! Reader syntax is retained by extent and kind, so the context does not borrow the parser's tree; the kind can
//! distinguish the reader from a differently typed child spanning the same bytes.

pub(crate) struct ValueRefScope {
    pub id: String,
    pub name: String,
    pub range: std::ops::Range<usize>,
    pub kind: &'static str,
}
