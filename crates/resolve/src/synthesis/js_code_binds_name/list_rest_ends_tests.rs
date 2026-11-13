use std::collections::BTreeSet;

use super::list_rest_ends::list_rest_ends;

// 4fdda779 name-matcher.ts:14065-14066 after the name: `(?:\s*\??\s*:PART*)?(?:\s*=PART*)?(?:\s*,(?:[^()]|PAREN)*)?`.
// Every end the pattern can reach, worked by hand from the text after the name.

fn ends(text: &str, end: usize) -> BTreeSet<usize> {
    list_rest_ends(text, end).into_iter().collect()
}

#[test]
fn default_then_the_rest_of_the_list() {
    // "Card = 1, b)": the name ends at 4; ` =` ends at 6, its parts at 7 and 8, `,` and the rest at 9, 10, 11.
    assert_eq!(ends("Card = 1, b)", 4), BTreeSet::from([4, 6, 7, 8, 9, 10, 11]));
}

#[test]
fn rest_of_the_list_holds_a_call() {
    // "Card, f(x), y)": the `)` of the list is at 13.
    assert!(ends("Card, f(x), y)", 4).contains(&13));
}

#[test]
fn optional_type_is_read() {
    // "Card?: T)": `?:` then ` T`, so the type can end at 7 and 8, before the `)`.
    assert_eq!(ends("Card?: T)", 4), BTreeSet::from([4, 6, 7, 8]));
}

#[test]
fn nothing_after_the_name_ends_there() {
    assert_eq!(ends("Card)", 4), BTreeSet::from([4]));
}
