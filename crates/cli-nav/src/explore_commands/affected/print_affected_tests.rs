use super::print_affected::print_affected;
use ::cli_support::ASCII_GLYPHS;

#[test]
fn zut_json_is_pretty_and_takes_precedence_over_quiet() {
    let mut out = Vec::new();
    print_affected(&["src/a.ts".into()], &["test/a.ts".into()], 2, true, true, &ASCII_GLYPHS, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "{\n  \"changedFiles\": [\n    \"src/a.ts\"\n  ],\n  \"affectedTests\": [\n    \"test/a.ts\"\n  ],\n  \"totalDependentsTraversed\": 2\n}\n");
}

#[test]
fn zut_quiet_prints_only_paths() {
    let mut out = Vec::new();
    print_affected(&["src/a.ts".into()], &["a.test".into(), "z.test".into()], 3, false, true, &ASCII_GLYPHS, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "a.test\nz.test\n");
}

#[test]
fn zut_human_output_has_heading_and_spacing() {
    let mut out = Vec::new();
    print_affected(&["src/a.ts".into()], &["a.test".into(), "z.test".into()], 3, false, false, &ASCII_GLYPHS, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), "\nAffected test files (2):\n\n  a.test\n  z.test\n\n");
}

#[test]
fn zut_human_empty_output_is_informational() {
    let mut out = Vec::new();
    print_affected(&["src/a.ts".into()], &[], 0, false, false, &ASCII_GLYPHS, &mut out).unwrap();
    assert_eq!(String::from_utf8(out).unwrap(), format!("{} No test files affected by the changed files.\n", ASCII_GLYPHS.info));
}
