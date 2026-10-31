use super::{glyphs_for_terminal, ASCII_GLYPHS, UNICODE_GLYPHS};

#[test]
fn is_one_of_the_two_sets_and_the_same_on_every_call() {
    let first = glyphs_for_terminal();
    assert!(*first == UNICODE_GLYPHS || *first == ASCII_GLYPHS);
    assert!(std::ptr::eq(first, glyphs_for_terminal()));
}
