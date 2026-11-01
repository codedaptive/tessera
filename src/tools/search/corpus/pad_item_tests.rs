use super::pad_item::pad_item;
use crate::tools::search::tokenize::fts_tokens;

#[test]
fn each_pad_has_its_own_id_and_a_term_no_text_tokenizes_to() {
    let (first, tokens) = pad_item(0);
    let (second, _) = pad_item(1);
    assert_ne!(first, second);
    assert!(first.starts_with('\u{1}'));
    assert_eq!(tokens.len(), 1);
    assert!(fts_tokens(&tokens[0]).is_empty());
}
