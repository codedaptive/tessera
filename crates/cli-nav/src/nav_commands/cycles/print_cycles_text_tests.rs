//! Text formatting of cycle groups, including the twelve-file display limit.

use super::print_cycles_text;
use ::cli_support::UNICODE_GLYPHS;

fn render(cycles: &[Vec<String>]) -> String {
    let mut out = Vec::new();
    print_cycles_text(cycles, &UNICODE_GLYPHS, &mut out).unwrap();
    String::from_utf8(out).unwrap()
}

#[test]
fn zut_empty_text_reports_no_circular_imports() {
    assert_eq!(render(&[]), "✓ No circular imports found\n");
}

#[test]
fn zut_one_group_text_has_singular_header_and_paths() {
    let cycles = vec![vec!["src/a.ts".into(), "src/b.ts".into()]];
    assert_eq!(render(&cycles), "\nCircular imports: 1 group, 2 files\n\n1. 2 files\n   src/a.ts\n   src/b.ts\n\n");
}

#[test]
fn zut_two_groups_text_has_plural_header_and_total() {
    let cycles = vec![vec!["a".into(), "b".into()], vec!["c".into(), "d".into(), "e".into()]];
    assert_eq!(render(&cycles), "\nCircular imports: 2 groups, 5 files\n\n1. 2 files\n   a\n   b\n\n2. 3 files\n   c\n   d\n   e\n\n");
}

#[test]
fn zut_long_group_text_shows_first_twelve_and_omission_count() {
    let cycles = vec![vec!["f00".into(), "f01".into(), "f02".into(), "f03".into(), "f04".into(), "f05".into(), "f06".into(), "f07".into(), "f08".into(), "f09".into(), "f10".into(), "f11".into(), "f12".into(), "f13".into()]];
    assert_eq!(render(&cycles), "\nCircular imports: 1 group, 14 files\n\n1. 14 files\n   f00\n   f01\n   f02\n   f03\n   f04\n   f05\n   f06\n   f07\n   f08\n   f09\n   f10\n   f11\n   ... and 2 more (--json lists them all)\n\n");
}

#[test]
fn zut_exactly_twelve_files_have_no_omission_line() {
    let cycles = vec![vec!["f00".into(), "f01".into(), "f02".into(), "f03".into(), "f04".into(), "f05".into(), "f06".into(), "f07".into(), "f08".into(), "f09".into(), "f10".into(), "f11".into()]];
    assert_eq!(render(&cycles), "\nCircular imports: 1 group, 12 files\n\n1. 12 files\n   f00\n   f01\n   f02\n   f03\n   f04\n   f05\n   f06\n   f07\n   f08\n   f09\n   f10\n   f11\n\n");
}
