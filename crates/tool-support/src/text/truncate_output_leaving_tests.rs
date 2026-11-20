use super::truncate_output_leaving::truncate_output_leaving;

#[test]
fn zut_truncate_output_leaving_exact_lowered_cap_is_unchanged() {
    let text = "a".repeat(14_500);
    assert_eq!(truncate_output_leaving(&text, 500), text);
}

#[test]
fn zut_truncate_output_leaving_one_unit_over_the_lowered_cap_is_cut() {
    let text = "a".repeat(14_501);
    let out = truncate_output_leaving(&text, 500);
    assert_eq!(out.len(), 14_524);
    assert!(out.starts_with(&"a".repeat(14_500)));
    assert!(out.ends_with("\n\n... (output truncated)"));
}

#[test]
fn zut_truncate_output_leaving_cuts_at_a_late_newline() {
    let text = format!("{}\n{}", "a".repeat(12_500), "b".repeat(2_000));
    let out = truncate_output_leaving(&text, 1_000);
    assert_eq!(out.len(), 12_524);
    assert!(out.starts_with(&"a".repeat(12_500)));
    assert!(out.ends_with("\n\n... (output truncated)"));
}

#[test]
fn zut_truncate_output_leaving_late_newline_threshold_uses_the_lowered_cap() {
    let text = format!("{}\n{}", "a".repeat(11_500), "b".repeat(3_000));
    let out = truncate_output_leaving(&text, 1_000);
    assert_eq!(out.len(), 11_524);
    assert!(out.starts_with(&"a".repeat(11_500)));
    assert!(out.ends_with("\n\n... (output truncated)"));
}

#[test]
fn zut_truncate_output_leaving_ignores_a_newline_past_the_lowered_cap() {
    let text = format!("{}\n{}", "a".repeat(14_200), "b".repeat(800));
    let out = truncate_output_leaving(&text, 1_000);
    assert_eq!(out.len(), 14_024);
    assert!(out.starts_with(&"a".repeat(14_000)));
    assert!(out.ends_with("\n\n... (output truncated)"));
}

#[test]
fn zut_truncate_output_leaving_zero_reserve_uses_the_original_cap() {
    let text = "x".repeat(15_001);
    let out = truncate_output_leaving(&text, 0);
    assert_eq!(out.len(), 15_024);
    assert!(out.starts_with(&"x".repeat(15_000)));
    assert!(out.ends_with("\n\n... (output truncated)"));
}

#[test]
fn zut_truncate_output_leaving_reserve_above_the_cap_saturates_to_zero() {
    assert_eq!(truncate_output_leaving("abc", 15_001), "\n\n... (output truncated)");
    assert_eq!(truncate_output_leaving("", 15_001), "");
}

#[test]
fn zut_truncate_output_leaving_keeps_a_non_bmp_character_whole() {
    let text = format!("{}😀z", "a".repeat(14_499));
    let out = truncate_output_leaving(&text, 500);
    assert_eq!(out.encode_utf16().count(), 14_525);
    assert!(out.starts_with(&"a".repeat(14_499)));
    assert!(out.ends_with("😀\n\n... (output truncated)"));
}
