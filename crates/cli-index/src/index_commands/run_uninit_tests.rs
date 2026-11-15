use super::run_uninit;
use crate::index_support::IndexOptions;
use ::cli_support::ASCII_GLYPHS;
use ::shared::test_support::TempDir;
use std::io::Cursor;

#[test]
fn rit_ansi_uninitialized_warning_colors_only_the_glyph() {
    let tmp = TempDir::new("cli-uninit-ansi");
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    let mut out = Vec::new();
    assert_eq!(run_uninit(&tmp.path, &IndexOptions::default(), &g, &mut Cursor::new(""), &mut out).unwrap(), 0);
    assert_eq!(String::from_utf8(out).unwrap(), format!("\x1b[33m⚠\x1b[0m CodeGraph is not initialized in {}\n", tmp.path.display()));
}

fn initialized(tmp: &TempDir) {
    ::store::location::create_directory(&tmp.path).unwrap();
    ::store::Store::open_writer(&::store::location::database_path(&tmp.path)).unwrap().close().unwrap();
}

#[test]
fn rit_ansi_confirmation_colors_the_entire_prompt() {
    let tmp = TempDir::new("cli-uninit-prompt-ansi");
    initialized(&tmp);
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    let mut out = Vec::new();
    run_uninit(&tmp.path, &IndexOptions::default(), &g, &mut Cursor::new("n\n"), &mut out).unwrap();
    assert!(String::from_utf8(out).unwrap().starts_with("\x1b[33m⚠ This will permanently delete all CodeGraph data. Continue? (y/N) \x1b[0m"));
}

#[test]
fn rit_ansi_cancelled_colors_info_glyph() {
    let tmp = TempDir::new("cli-uninit-cancel-ansi");
    initialized(&tmp);
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    let mut out = Vec::new();
    run_uninit(&tmp.path, &IndexOptions::default(), &g, &mut Cursor::new("n\n"), &mut out).unwrap();
    assert!(String::from_utf8(out).unwrap().ends_with("\x1b[34mℹ\x1b[0m Cancelled\n"));
}

#[test]
fn rit_ansi_removed_colors_success_glyph() {
    let tmp = TempDir::new("cli-uninit-removed-ansi");
    initialized(&tmp);
    let g = ::cli_support::Glyphs { colors: ::cli_support::ANSI_COLORS, ..::cli_support::UNICODE_GLYPHS };
    let mut out = Vec::new();
    run_uninit(&tmp.path, &IndexOptions { force: true, ..IndexOptions::default() }, &g, &mut Cursor::new(""), &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), format!("\x1b[32m✓\x1b[0m Removed CodeGraph from {}\n", tmp.path.display()));
}

#[test]
fn rit_uninitialized_uninit_is_a_successful_no_op_without_reading_confirmation() {
    let tmp = TempDir::new("cli-uninit-missing"); let mut out = Vec::new();
    assert_eq!(run_uninit(&tmp.path, &IndexOptions::default(), &ASCII_GLYPHS,
        &mut Cursor::new("y\n"), &mut out).unwrap(), 0);
    assert!(String::from_utf8(out).unwrap().contains("CodeGraph is not initialized in"));
    assert!(!tmp.join(".codegraph").exists());
}
