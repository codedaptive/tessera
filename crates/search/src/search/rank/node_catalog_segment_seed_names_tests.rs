use super::rank_fixture::{catalog, node};

fn words(list: &[&str]) -> Vec<String> {
    list.iter().map(|w| w.to_string()).collect()
}

#[test]
fn a_name_must_carry_two_of_the_query_words() {
    let cat = catalog(&[
        node("1", "ParseConfig", "a.rs"),
        node("2", "LoadConfig", "a.rs"),
        node("3", "RenderView", "a.rs"),
    ]);
    assert_eq!(
        cat.segment_seed_names(&words(&["parse", "config"]), 8),
        vec!["ParseConfig"]
    );
}

#[test]
fn equal_coverage_is_ordered_by_length_then_by_name_and_cut_to_the_limit() {
    let cat = catalog(&[
        node("1", "ParseConfig", "a.rs"),
        node("2", "ConfigParse", "a.rs"),
        node("3", "ParseOrConfig", "a.rs"),
    ]);
    assert_eq!(
        cat.segment_seed_names(&words(&["parse", "config"]), 2),
        vec!["ConfigParse", "ParseConfig"]
    );
}

#[test]
fn a_single_rare_word_seeds_the_names_that_carry_it_shortest_first() {
    let cat = catalog(&[
        node("1", "WidgetRenderer", "a.rs"),
        node("2", "WidgetFactory", "a.rs"),
    ]);
    assert_eq!(
        cat.segment_seed_names(&words(&["widget"]), 8),
        vec!["WidgetFactory", "WidgetRenderer"]
    );
}

#[test]
fn a_rare_word_held_by_one_name_seeds_nothing() {
    let cat = catalog(&[node("1", "GadgetBox", "a.rs")]);
    assert!(cat.segment_seed_names(&words(&["gadget"]), 8).is_empty());
}

#[test]
fn a_rare_word_fallback_skips_names_that_split_into_one_segment() {
    let cat = catalog(&[node("1", "Widget", "a.rs"), node("2", "WidgetCache", "a.rs")]);
    assert_eq!(
        cat.segment_seed_names(&words(&["widget"]), 8),
        vec!["WidgetCache"]
    );
}
