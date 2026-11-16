use super::extract_tail_ident::extract_tail_ident;

// Fork express.ts:13-17.
#[test]
fn zut_drops_whitespace_and_one_trailing_empty_call() {
    assert_eq!(extract_tail_ident(" obj . handler ( ) "), Some("handler".to_string()));
    assert_eq!(extract_tail_ident(" handler ( ) ( ) "), None);
}

// Fork express.ts:13-17.
#[test]
fn zut_extracts_last_identifier_or_whole_identifier() {
    assert_eq!(extract_tail_ident("service._handle2"), Some("_handle2".to_string()));
    assert_eq!(extract_tail_ident("handler"), Some("handler".to_string()));
}

// Fork express.ts:13-17.
#[test]
fn zut_rejects_non_identifier_tail() {
    assert_eq!(extract_tail_ident("obj.2bad"), None);
    assert_eq!(extract_tail_ident("obj.$handler"), None);
    assert_eq!(extract_tail_ident("obj.handler(arg)"), None);
    assert_eq!(extract_tail_ident(""), None);
}
