//! `Store::file_language_counts`: only languages with files.

use ::shared::Language;
use crate::database::test_store::seeded;

#[test]
fn counts_the_languages_present() {
    let (_dir, store) = seeded("file-language-counts");
    assert_eq!(
        store.file_language_counts().expect("count"),
        [(Language::Typescript, 2)]
    );
}
