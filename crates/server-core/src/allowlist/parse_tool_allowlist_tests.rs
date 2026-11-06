use super::parse_tool_allowlist;

fn names(items: &[&str]) -> Option<Vec<String>> {
    Some(items.iter().map(|s| s.to_string()).collect())
}

#[test]
fn splits_on_commas_trims_and_drops_the_prefix() {
    assert_eq!(
        parse_tool_allowlist(" codegraph_explore , search "),
        names(&["explore", "search"])
    );
    assert_eq!(
        parse_tool_allowlist("explore,impact"),
        names(&["explore", "impact"])
    );
}

#[test]
fn empty_entries_are_dropped_and_nothing_left_is_no_allowlist() {
    assert_eq!(parse_tool_allowlist("node,,"), names(&["node"]));
    assert_eq!(parse_tool_allowlist(""), None);
    assert_eq!(parse_tool_allowlist("   "), None);
    assert_eq!(parse_tool_allowlist(","), None);
    assert_eq!(parse_tool_allowlist("codegraph_"), None);
}

#[test]
fn only_one_leading_prefix_is_removed() {
    assert_eq!(
        parse_tool_allowlist("codegraph_codegraph_x"),
        names(&["codegraph_x"])
    );
}
