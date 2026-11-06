use super::lock_contention_reason::lock_contention_reason;
use crate::shared::PROGRAM_NAME;

#[test]
fn the_forks_text_names_this_program() {
    assert_eq!(
        lock_contention_reason(),
        format!(
            "CodeGraph file lock held by another process past the retry budget; auto-sync disabled. Run \
             `{PROGRAM_NAME} sync` once the other writer finishes (or install git sync hooks) to refresh the graph."
        )
    );
}
