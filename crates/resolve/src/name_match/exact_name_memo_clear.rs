//! `ExactNameMemo::clear`.

use std::sync::PoisonError;

use super::exact_name_memo::ExactNameMemo;

impl ExactNameMemo {
    /// Forget every file read and scan made so far (the graph or the files changed).
    pub fn clear(&self) {
        self.files.lock().unwrap_or_else(PoisonError::into_inner).clear();
        *self.package_objects.lock().unwrap_or_else(PoisonError::into_inner) = None;
        self.csharp.clear();
        self.dart.clear();
        self.python.clear();
    }
}
