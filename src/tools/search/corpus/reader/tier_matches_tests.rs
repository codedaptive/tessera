use std::collections::HashSet;

use super::open_tier_index::open_tier_index;
use super::tier_matches::tier_matches;
use crate::shared::test_support::TempDir;
use crate::tools::search::corpus::build_base::build_base;

fn list(terms: &[&str]) -> Vec<String> {
    terms.iter().map(|t| t.to_string()).collect()
}

#[test]
fn each_list_is_any_of_its_terms_and_the_lists_intersect() {
    let dir = TempDir::new("tier-matches");
    let path = dir.join("t.db");
    let docs = [
        ("n1", "f", list(&["get", "user"])),
        ("n2", "f", list(&["getter", "user"])),
        ("n3", "f", list(&["get", "name"])),
    ];
    build_base(&path, &docs).unwrap();
    let tier = open_tier_index(&path).unwrap().unwrap();
    let found = tier_matches(&tier, &[list(&["get", "getter"]), list(&["user"])]);
    assert_eq!(found, HashSet::from(["n1".to_string(), "n2".to_string()]));
    assert!(tier_matches(&tier, &[list(&["name"]), list(&["user"])]).is_empty());
    assert!(tier_matches(&tier, &[]).is_empty());
}
