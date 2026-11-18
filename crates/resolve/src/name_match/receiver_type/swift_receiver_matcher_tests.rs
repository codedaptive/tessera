//! A Swift receiver's type read off its declaring line.

use super::swift_receiver_matcher::swift_receiver_matcher;

fn read(receiver: &str, line: &str) -> Option<String> {
    swift_receiver_matcher(receiver).expect("pattern")(line)
        .into_iter()
        .next()
}

#[test]
fn a_constructed_local_with_or_without_type_arguments() {
    assert_eq!(
        read("lg", "    let lg = Logger(level: 1)").as_deref(),
        Some("Logger")
    );
    assert_eq!(
        read("p", "var p = Pool<String>(size: 2)").as_deref(),
        Some("Pool")
    );
    assert_eq!(
        read("heap", "    var heap = TopKHeap()").as_deref(),
        Some("TopKHeap")
    );
    assert_eq!(read("x", "let x = make()"), None);
}

#[test]
fn a_try_or_await_initializer_only_when_no_member_follows() {
    assert_eq!(
        read(
            "storage",
            "let storage = try! DiskStorage.Backend<String>(config: c)"
        )
        .as_deref(),
        Some("DiskStorage.Backend")
    );
    assert_eq!(
        read("s", "let s = try await Session(url: u,").as_deref(),
        Some("Session")
    );
    assert_eq!(read("r", "let r = try! Realm().write { }"), None);
    assert_eq!(read("r", "let r = try? Realm()?.objects()"), None);
    assert_eq!(
        read("channel", "channel = try ServerBootstrap(group: g)"),
        None
    );
}

#[test]
fn an_annotation_or_a_parameter() {
    assert_eq!(
        read("p", "func f(_ p: ProjectType) -> Int {").as_deref(),
        Some("ProjectType")
    );
    assert_eq!(
        read("cache", "var cache: ImageCache!").as_deref(),
        Some("ImageCache")
    );
    assert_eq!(read("arr", "let arr: [Int] = [3, 1]"), None);
    assert_eq!(read("x", "let xs: Foo = Foo()"), None);
}

#[test]
fn a_receiver_with_dots_is_matched_as_written() {
    assert_eq!(
        read("self.cache", "self.cache = Cache()").as_deref(),
        Some("Cache")
    );
    assert_eq!(read("self.cache", "selfXcache = Cache()"), None);
}

#[test]
fn regex_once_swift_boundaries_literal_unicode_and_lines() {
    for (receiver, line, expected) in [
        ("foo", "myfoo = Bar()", None),
        ("foo", "foo2: Bar", None),
        ("foo", "foo.x = Bar()", None),
        ("a.b", "aXb = Bar()", None),
        ("a.b", "a.b = Bar()", Some("Bar")),
        ("café", "café: Bar", None),
        ("café", "xcafé: Bar", None),
        ("café", "cafée: Bar", None),
        ("foo", "other\nfoo = Bar()", Some("Bar")),
        ("", " = Bar()", None),
    ] {
        assert_eq!(read(receiver, line).as_deref(), expected, "{receiver:?} {line:?}");
    }
}

#[test]
fn every_pattern_that_matches_in_order() {
    let m = swift_receiver_matcher("v").expect("pattern");
    assert_eq!(m("let v = try! Leaf() // v: Base"), ["Leaf", "Base"]);
    assert_eq!(m("v = Leaf() ; let v = try Tape()"), ["Leaf", "Tape"]);
    assert!(m("print(v)").is_empty());
}
