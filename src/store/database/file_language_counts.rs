//! `Store::file_language_counts`: files per language.

use super::store::Store;
use super::store_error::StoreError;
use super::value_counts::value_counts;
use crate::shared::Language;

impl Store {
    /// The number of files of each language that has any, in `Language::ALL` order (the fork's `getStats`
    /// `filesByLanguage`).
    pub fn file_language_counts(&self) -> Result<Vec<(Language, usize)>, StoreError> {
        value_counts(
            self.rows().as_ref(),
            "files",
            "language",
            Language::ALL,
            Language::as_str,
        )
    }
}
