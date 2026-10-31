use crate::extract::discover::UniquePaths;

#[test]
fn starts_empty() {
    let paths = UniquePaths::default();
    assert!(paths.order.is_empty() && paths.seen.is_empty());
}
