use super::EnsureOutcome;

#[test]
fn outcomes_are_written_by_the_forks_kinds() {
    let json = |outcome: EnsureOutcome| serde_json::to_string(&outcome).unwrap();
    assert_eq!(json(EnsureOutcome::Ready { root: "/p".into() }), r#"{"kind":"ready","root":"/p"}"#);
    assert_eq!(json(EnsureOutcome::Building { root: "/p".into() }), r#"{"kind":"building","root":"/p"}"#);
    assert_eq!(json(EnsureOutcome::NoIndex {}), r#"{"kind":"none"}"#);
    assert_eq!(serde_json::from_str::<EnsureOutcome>(r#"{"kind":"none"}"#).unwrap(), EnsureOutcome::NoIndex {});
}
