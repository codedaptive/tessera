use super::{glyphs_for_terminal, ANSI_COLORS, ASCII_GLYPHS, PLAIN_COLORS, UNICODE_GLYPHS};

#[test]
fn chosen_glyphs_match_one_of_the_plain_sets() {
    let mut chosen = *glyphs_for_terminal();
    chosen.colors = PLAIN_COLORS;
    assert!(chosen == UNICODE_GLYPHS || chosen == ASCII_GLYPHS);
}

#[test]
fn chosen_colors_match_one_of_the_palettes() {
    let colors = glyphs_for_terminal().colors;
    assert!(colors == ANSI_COLORS || colors == PLAIN_COLORS);
}

#[test]
fn chosen_glyphs_have_the_same_pointer_on_every_call() {
    let first = glyphs_for_terminal();
    for _ in 0..10 {
        assert!(std::ptr::eq(first, glyphs_for_terminal()));
    }
}
