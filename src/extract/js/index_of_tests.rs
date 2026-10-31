use super::index_of;

#[test]
fn finds_the_first_match_at_or_after_from() {
    assert_eq!(index_of(b"a-->b-->", b"-->", 0), Some(1));
    assert_eq!(index_of(b"a-->b-->", b"-->", 2), Some(5));
    assert_eq!(index_of(b"a-->", b"-->", 1), Some(1));
}

#[test]
fn none_when_absent_or_from_is_past_the_end() {
    assert_eq!(index_of(b"abc", b"x", 0), None);
    assert_eq!(index_of(b"abc", b"c", 3), None);
    assert_eq!(index_of(b"abc", b"c", 9), None);
}
