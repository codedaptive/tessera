use super::{FILE_LEVEL_LANGUAGES, TS_SIDE_LANGUAGES};
use crate::shared::Language;

#[test]
fn is_the_fork_s_file_level_only_set() {
    assert_eq!(FILE_LEVEL_LANGUAGES, [Language::Yaml, Language::Twig, Language::Properties]);
}

#[test]
fn every_one_is_a_language_the_kernel_does_not_extract_and_xml_is_not_one() {
    assert!(FILE_LEVEL_LANGUAGES.iter().all(|l| TS_SIDE_LANGUAGES.contains(l)));
    assert!(!FILE_LEVEL_LANGUAGES.contains(&Language::Xml));
}
