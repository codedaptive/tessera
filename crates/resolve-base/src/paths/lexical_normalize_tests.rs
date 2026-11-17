//! Windows prefixes (`Component::Prefix`) are handled by reading only and are unexercised on this platform.

use std::ffi::OsStr;
use std::path::Path;

use crate::paths::lexical_normalize;

#[test]
fn zut_dots_and_parent_collapse_in_absolute_path() {
    assert_eq!(lexical_normalize(Path::new("/a/./b/../c")).as_os_str(), OsStr::new("/a/c"));
}

#[test]
fn zut_parent_at_root_stays_at_root() {
    assert_eq!(lexical_normalize(Path::new("/..")).as_os_str(), OsStr::new("/"));
}

#[test]
fn zut_parent_after_popping_to_root_stays_at_root() {
    assert_eq!(lexical_normalize(Path::new("/a/../..")).as_os_str(), OsStr::new("/"));
}

#[test]
fn zut_relative_parent_beyond_names_is_retained() {
    assert_eq!(lexical_normalize(Path::new("a/../../x")).as_os_str(), OsStr::new("../x"));
}

#[test]
fn zut_consecutive_leading_parents_are_retained() {
    assert_eq!(lexical_normalize(Path::new("../../x")).as_os_str(), OsStr::new("../../x"));
}

#[test]
fn zut_repeated_separators_and_trailing_dot_are_removed() {
    assert_eq!(lexical_normalize(Path::new("a//b/.")).as_os_str(), OsStr::new("a/b"));
}

#[test]
fn zut_empty_path_remains_empty() {
    assert_eq!(lexical_normalize(Path::new("")).as_os_str(), OsStr::new(""));
}

#[test]
fn zut_leading_parent_survives_later_name_pop() {
    assert_eq!(lexical_normalize(Path::new("../a/..")).as_os_str(), OsStr::new(".."));
}
