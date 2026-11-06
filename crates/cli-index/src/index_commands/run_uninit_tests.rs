use super::run_uninit;
use crate::index_support::IndexOptions;
use ::cli_support::ASCII_GLYPHS;
use ::shared::test_support::TempDir;
use std::io::Cursor;

#[test]
fn uninitialized_uninit_is_a_successful_no_op_without_reading_confirmation() {
    let tmp = TempDir::new("cli-uninit-missing"); let mut out = Vec::new();
    assert_eq!(run_uninit(&tmp.path, &IndexOptions::default(), &ASCII_GLYPHS,
        &mut Cursor::new("y\n"), &mut out).unwrap(), 0);
    assert!(String::from_utf8(out).unwrap().contains("CodeGraph is not initialized in"));
    assert!(!tmp.join(".codegraph").exists());
}
