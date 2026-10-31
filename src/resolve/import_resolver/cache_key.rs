//! `cache_key`: the key of something read for a file in a language.

use crate::shared::Language;

/// A key naming `rest` as read for `file` in `language`.
pub(super) fn cache_key(file: &str, language: Language, rest: &str) -> String {
    format!("{}\0{file}\0{rest}", language.as_str())
}
