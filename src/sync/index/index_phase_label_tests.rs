use super::IndexPhase;

#[test]
fn index_phase_label_matches_the_fork() {
    // Fork 4fdda779, src/extraction/index.ts:83 defines the progress phase strings.
    assert_eq!(IndexPhase::Scanning.label(), "scanning");
    assert_eq!(IndexPhase::Parsing.label(), "parsing");
    assert_eq!(IndexPhase::Storing.label(), "storing");
    assert_eq!(IndexPhase::Resolving.label(), "resolving");
    assert_eq!(IndexPhase::Linking.label(), "linking");
}
