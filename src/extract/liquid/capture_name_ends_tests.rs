use super::{capture_name_ends, TagOccurrence};

fn ends(text: &str, len: usize) -> bool {
    capture_name_ends(text.as_bytes(), &TagOccurrence { index: 0, len, groups: vec![], text_end: text.len() })
}

#[test]
fn a_name_ends_at_space_a_close_or_the_end_of_its_text() {
    assert!(ends("capture a %}", 9));
    assert!(ends("capture a\t", 9));
    assert!(ends("capture a\r", 9));
    assert!(ends("capture a%}", 9));
    assert!(ends("capture a-%}", 9));
    assert!(ends("capture a", 9));
    assert!(ends("capture 'a' %}", 11));
}

#[test]
fn a_name_going_on_with_anything_else_does_not() {
    assert!(!ends("capture a-name %}", 9));
    assert!(!ends("capture a.name %}", 9));
    assert!(!ends("capture 'a'b %}", 11));
    assert!(!ends("capture a-}", 9));
}

#[test]
fn the_end_is_the_end_of_the_text_matched_in_not_of_the_view() {
    let view = b"capture a|rest";
    assert!(capture_name_ends(view, &TagOccurrence { index: 0, len: 9, groups: vec![], text_end: 9 }));
    assert!(!capture_name_ends(view, &TagOccurrence { index: 0, len: 9, groups: vec![], text_end: 14 }));
}
