use std::collections::HashSet;

use crate::discover::IndexAnswer;

#[test]
fn every_answer_has_its_own_nonempty_words() {
    let answers = [
        IndexAnswer::Indexed,
        IndexAnswer::OutsideRoot,
        IndexAnswer::Missing,
        IndexAnswer::NotAFile,
        IndexAnswer::Excluded,
        IndexAnswer::Ignored,
        IndexAnswer::NotSource,
    ];
    let texts: HashSet<String> = answers.iter().map(ToString::to_string).collect();
    for answer in answers {
        assert!(!answer.to_string().is_empty(), "{answer:?} renders empty");
    }
    assert_eq!(texts.len(), 7, "two answers share their words: {texts:?}");
}
