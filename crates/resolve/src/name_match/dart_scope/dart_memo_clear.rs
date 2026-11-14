//! `DartMemo::clear`.

use std::sync::PoisonError;

use super::dart_memo::DartMemo;
use super::library::DartLibraries;

impl DartMemo {
    /// Forget everything kept so far (fork `clearDartLibraryMemos`, `dart-libraries.ts:398-400`).
    pub(crate) fn clear(&self) {
        *self.libraries.lock().unwrap_or_else(PoisonError::into_inner) = DartLibraries::default();
    }
}
