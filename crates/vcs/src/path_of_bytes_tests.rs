//! Expected paths are written out by hand: on unix the name's own bytes, off unix the lossy decode with U+FFFD.

use crate::path_of_bytes::path_of_bytes;
use std::path::PathBuf;

#[cfg(unix)]
#[test]
fn a_non_utf8_name_keeps_its_bytes_on_unix() {
    use std::os::unix::ffi::OsStrExt;
    assert_eq!(path_of_bytes(b"caf\xe9.ts").as_os_str().as_bytes(), b"caf\xe9.ts");
}

#[test]
fn a_utf8_name_round_trips() {
    assert_eq!(path_of_bytes("src/caf\u{e9}.ts".as_bytes()), PathBuf::from("src/caf\u{e9}.ts"));
}

#[cfg(not(unix))]
#[test]
fn a_non_utf8_name_decodes_lossily_off_unix() {
    assert_eq!(path_of_bytes(b"caf\xe9.ts"), PathBuf::from("caf\u{FFFD}.ts"));
}
