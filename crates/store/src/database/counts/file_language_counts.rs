//! `Store::file_language_counts`: files per language.

use ::shared::Language;
use crate::database::base::store::Store;
use crate::database::base::store_error::StoreError;
use crate::database::counts::value_counts::value_counts;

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
