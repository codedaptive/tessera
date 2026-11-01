use super::sink_warning::sink_warning;

#[test]
fn the_warning_names_the_step_the_error_and_the_rebuild() {
    assert_eq!(
        sink_warning("commit", "disk full"),
        "search sidecar: commit failed (disk full); the sidecar is rebuilt at the next startup"
    );
}
