use super::sink_warning::sink_warning;

#[test]
fn the_warning_names_the_step_the_error_and_what_it_means_for_search() {
    assert_eq!(
        sink_warning("commit", "disk full"),
        "search sidecar: commit failed (disk full); search can miss recent changes until the sidecar is rebuilt"
    );
}
