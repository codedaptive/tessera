use super::Dirty;

#[test]
fn clean_and_changed_trees_are_told_apart_and_survive_a_clone() {
    assert_ne!(Dirty::None, Dirty::Unknown);
    assert_eq!(Dirty::Unknown.clone(), Dirty::Unknown);
    assert_eq!(Dirty::None.clone(), Dirty::None);
}
