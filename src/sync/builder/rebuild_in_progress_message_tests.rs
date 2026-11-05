use super::REBUILD_IN_PROGRESS_MESSAGE;

// Fork fences.ts:37: shared with the CLI's own rebuild refusal.
#[test]
fn fence_rebuild_refusal_matches_the_cli_text() {
    assert_eq!(REBUILD_IN_PROGRESS_MESSAGE, "Another index rebuild is already in progress.");
}
