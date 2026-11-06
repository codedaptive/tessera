use super::format_symbol_not_found;

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

#[test]
fn no_other_name_is_plain_not_found() {
    assert_eq!(format_symbol_not_found("parse", &[]), "Symbol \"parse\" not found");
    // The symbol itself is never a suggestion.
    assert_eq!(format_symbol_not_found("parse", &names(&["parse", "parse"])), "Symbol \"parse\" not found");
}

#[test]
fn up_to_three_distinct_other_names_are_suggested_in_first_seen_order() {
    assert_eq!(
        format_symbol_not_found("pars", &names(&["parse", "parser", "parse", "pars", "parseAll", "parseOne"])),
        "Symbol \"pars\" not found — did you mean: parse, parser, parseAll?"
    );
    assert_eq!(format_symbol_not_found("x", &names(&["xy"])), "Symbol \"x\" not found — did you mean: xy?");
}
