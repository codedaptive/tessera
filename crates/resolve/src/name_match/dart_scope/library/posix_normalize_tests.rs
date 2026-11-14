//! Node's `path.posix.normalize`, which the fork's `dart-libraries.ts:506`, `537` and `540` rest on.

use super::posix_normalize::posix_normalize;

#[test]
fn dart_dot_and_double_dot_segments_resolve() {
    assert_eq!(posix_normalize("lib/./src/../a.dart"), "lib/a.dart");
    assert_eq!(posix_normalize("./lib//a.dart"), "lib/a.dart");
}

#[test]
fn dart_double_dot_past_the_start_stays_unless_absolute() {
    assert_eq!(posix_normalize("lib/../../x"), "../x");
    assert_eq!(posix_normalize("/../x"), "/x");
}

#[test]
fn dart_empty_results_are_dot() {
    assert_eq!(posix_normalize("a/.."), ".");
    assert_eq!(posix_normalize("a/../"), "./");
    assert_eq!(posix_normalize(""), ".");
}

#[test]
fn dart_a_trailing_slash_stays() {
    assert_eq!(posix_normalize("pkgs/a/"), "pkgs/a/");
}
