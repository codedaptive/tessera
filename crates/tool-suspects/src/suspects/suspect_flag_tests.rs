use super::*;

#[test]
fn flag_names_and_weights_follow_fork_order() {
    use SuspectFlag::*;
    let flags = [StdCollision, MissingImport, SeveralDefinitions, LowConfidence];
    assert_eq!(flags.iter().map(|f| f.as_str()).collect::<Vec<_>>(), ["std-collision", "missing-import", "several-definitions", "low-confidence"]);
    assert_eq!(flags.iter().map(|f| f.weight()).collect::<Vec<_>>(), [4, 3, 2, 1]);
}

#[test]
fn sorted_flags_come_out_in_fork_order() {
    use SuspectFlag::*;
    let set: std::collections::BTreeSet<_> = [LowConfidence, StdCollision, SeveralDefinitions, MissingImport].into();
    assert_eq!(set.into_iter().collect::<Vec<_>>(), [StdCollision, MissingImport, SeveralDefinitions, LowConfidence]);
}
