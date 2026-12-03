//! `TsFieldMemo::clear`.

use std::sync::PoisonError;

use super::ts_field_memo::TsFieldMemo;

impl TsFieldMemo {
    /// Forget every class's lines, field declaration and named class kept so far (the graph or the files changed).
    /// `position_probes` is left: only whether it moves during one read matters, never its value.
    pub(crate) fn clear(&self) {
        self.class_lines.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.declarations.lock().unwrap_or_else(PoisonError::into_inner).clear();
        self.named_classes.lock().unwrap_or_else(PoisonError::into_inner).clear();
    }
}
