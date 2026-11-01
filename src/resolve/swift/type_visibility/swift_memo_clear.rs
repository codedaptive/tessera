//! `SwiftMemo::clear`.

use super::swift_memo::SwiftMemo;

impl SwiftMemo {
    /// Forget everything worked out so far (the graph changed).
    pub fn clear(&mut self) {
        *self = SwiftMemo::default();
    }
}
