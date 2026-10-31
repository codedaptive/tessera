use super::index_of;

#[test]
fn finds_from_an_offset_or_gives_none() {
    assert_eq!(index_of(b"a*/b*/", 0, b"*/"), Some(1));
    assert_eq!(index_of(b"a*/b*/", 2, b"*/"), Some(4));
    assert_eq!(index_of(b"a*/", 3, b"*/"), None);
    assert_eq!(index_of(b"a", 9, b"x"), None);
    assert_eq!(index_of(&[1u16, 0xE9, 2], 0, &[0xE9, 2]), Some(1));
}
