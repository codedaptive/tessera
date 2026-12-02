//! Compare normalized paths as paths, including on Windows.

use std::path::Path;

use crate::paths::lexical_normalize;

#[test]
fn zut_lexical_normalize() {
    let cases = [
        ("/a/./b/../c", "/a/c"),
        ("/..", "/"),
        ("/a/../..", "/"),
        ("a/../../x", "../x"),
        ("../../x", "../../x"),
        ("a//b/.", "a/b"),
        ("", ""),
        ("../a/..", ".."),
        #[cfg(windows)]
        (r"C:\a\..\..\x", r"C:\x"),
    ];
    let mut failures = Vec::new();
    for (input, expected) in cases {
        let actual = lexical_normalize(Path::new(input));
        if actual != Path::new(expected) {
            failures.push(format!("input={input:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
