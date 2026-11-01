use super::open_tier_index::open_tier_index;
use crate::shared::test_support::TempDir;
use crate::tools::search::corpus::build_base::build_base;
use crate::tools::search::corpus::pads_for::pads_for;

#[test]
fn a_missing_tier_is_none_and_is_not_created() {
    let dir = TempDir::new("open-tier-missing");
    assert!(open_tier_index(&dir.join("t.db")).unwrap().is_none());
    assert!(!dir.join("t.db").exists());
}

#[test]
fn a_tier_counts_its_documents_with_the_padding() {
    let dir = TempDir::new("open-tier");
    let path = dir.join("t.db");
    build_base(&path, &[("n1", "a.ts", vec!["x".to_string()])]).unwrap();
    let tier = open_tier_index(&path).unwrap().unwrap();
    assert_eq!(tier.documents as i64, 1 + pads_for(1));
}
