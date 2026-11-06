//! `RustMemo::clear`.

use super::rust_memo::RustMemo;

impl RustMemo {
    /// Forget everything read and worked out so far (the graph or the files changed).
    pub fn clear(&mut self) {
        *self = RustMemo::default();
    }
}
