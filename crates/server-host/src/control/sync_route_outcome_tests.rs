use super::SyncRouteOutcome;

#[test]
fn zut_variants_are_distinct_and_clone_by_value() {
    let outcomes = [SyncRouteOutcome::Synced, SyncRouteOutcome::NotRouted("x".into()), SyncRouteOutcome::NoServer, SyncRouteOutcome::LockContended("x".into()), SyncRouteOutcome::Failed("x".into())];
    fn requires_eq<T: Eq>() {}
    requires_eq::<SyncRouteOutcome>();
    for (i, outcome) in outcomes.iter().enumerate() {
        assert_eq!(*outcome, outcome.clone());
        for other in &outcomes[i + 1..] { assert_ne!(outcome, other); }
    }
    assert_ne!(SyncRouteOutcome::Failed("x".into()), SyncRouteOutcome::Failed("y".into()));
}
