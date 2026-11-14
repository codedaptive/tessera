use super::HrefLiteral;

fn literal() -> HrefLiteral {
    HrefLiteral {
        path: "/a/\u{0}".into(),
        display: "/a/${…}?x=1".into(),
        alternates: vec![HrefLiteral { path: "/b".into(), display: "/b".into(), alternates: Vec::new() }],
    }
}

// Fork frameworks/expo-router.ts:284-295: path, display and alternates travel together.
#[test]
fn zut_clone_keeps_path_display_and_alternates() {
    let copy = literal().clone();
    assert_eq!(copy.path, "/a/\u{0}");
    assert_eq!(copy.display, "/a/${…}?x=1");
    assert_eq!(copy.alternates.iter().map(|a| a.path.as_str()).collect::<Vec<_>>(), ["/b"]);
    assert_eq!(copy, literal());
}

// Fork frameworks/expo-router.ts:284-295: two hrefs naming the same path but written differently differ.
#[test]
fn zut_different_display_is_a_different_href() {
    let other = HrefLiteral { display: "/a/${…}".into(), ..literal() };
    assert_ne!(other, literal());
}
