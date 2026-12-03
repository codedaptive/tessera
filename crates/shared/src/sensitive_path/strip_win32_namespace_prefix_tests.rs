//! The Windows path wrapper keeps every unit outside the prefix, a lone surrogate included.

use std::ffi::OsString;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::PathBuf;

use super::strip_win32_namespace_prefix::strip_win32_namespace_prefix;

#[test]
fn a_lone_surrogate_survives_the_strip() {
    let wide = |s: &str| s.encode_utf16().collect::<Vec<u16>>();
    let input = [wide(r"\\?\C:\x"), vec![0xD800], wide("y")].concat();
    let expected = [wide(r"C:\x"), vec![0xD800], wide("y")].concat();
    let got = strip_win32_namespace_prefix(&PathBuf::from(OsString::from_wide(&input)));
    assert_eq!(got.as_os_str().encode_wide().collect::<Vec<u16>>(), expected);
}
