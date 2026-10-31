use super::ServerConnect;

#[test]
fn an_other_version_outcome_names_the_version() {
    let outcome = ServerConnect::OtherVersion("2.0.0".into());
    assert!(format!("{outcome:?}").contains("2.0.0"));
    assert!(matches!(
        ServerConnect::Unreachable,
        ServerConnect::Unreachable
    ));
}
