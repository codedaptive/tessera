use super::JobKind;

#[test]
fn kinds_are_written_by_the_forks_names() {
    let names: Vec<String> = [
        JobKind::Sync,
        JobKind::CatchUp,
        JobKind::WatchSync,
        JobKind::Seed,
        JobKind::ColdBuild,
        JobKind::Recover,
        JobKind::Open,
        JobKind::Teardown,
        JobKind::Housekeeping,
    ]
    .iter()
    .map(|kind| serde_json::to_string(kind).unwrap())
    .collect();
    assert_eq!(
        names,
        ["\"sync\"", "\"catch-up\"", "\"watch-sync\"", "\"seed\"", "\"cold-build\"", "\"recover\"", "\"open\"", "\"teardown\"",
         "\"housekeeping\""]
    );
    assert_eq!(serde_json::from_str::<JobKind>("\"catch-up\"").unwrap(), JobKind::CatchUp);
    assert!(serde_json::from_str::<JobKind>("\"rebuild\"").is_err(), "an unknown kind is not read");
}
