use super::run_sync;
use crate::cli::{index_support::IndexOptions, ASCII_GLYPHS, ServeEnv};
use crate::shared::test_support::TempDir;

#[test]
fn ansi_uninitialized_sync_colors_error_glyph() {
    let tmp = TempDir::new("cli-sync-ansi");
    let g = crate::cli::Glyphs { colors: crate::cli::ANSI_COLORS, ..crate::cli::UNICODE_GLYPHS };
    let mut err = Vec::new();
    assert_eq!(run_sync(&tmp.path, &IndexOptions::default(), &ServeEnv::default(), &g, &mut Vec::new(), &mut err).unwrap(), 1);
    assert_eq!(String::from_utf8(err).unwrap(), format!("\x1b[31m✗\x1b[0m CodeGraph not initialized in {}\n", tmp.path.display()));
}

#[test]
fn quiet_uninitialized_sync_fails_silently_and_normal_sync_names_the_project() {
    let tmp = TempDir::new("cli-sync-missing");
    for quiet in [false, true] {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let status = run_sync(&tmp.path, &IndexOptions { quiet, ..IndexOptions::default() }, &ServeEnv::default(), &ASCII_GLYPHS, &mut out, &mut err).unwrap();
        assert_eq!(status, 1); assert!(out.is_empty());
        assert_eq!(err.is_empty(), quiet);
    }
}
