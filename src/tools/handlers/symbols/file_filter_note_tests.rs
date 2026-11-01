use super::file_filter_note::file_filter_note;

#[test]
fn only_a_hint_that_matched_nothing_has_a_note() {
    assert_eq!(file_filter_note("run", Some("x.rs"), false), "");
    assert_eq!(
        file_filter_note("run", Some("x.rs"), true),
        "\n\n> **Note:** no definition of \"run\" matches file \"x.rs\" — showing all definitions instead."
    );
}
