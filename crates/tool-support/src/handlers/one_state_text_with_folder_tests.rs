use ::store::{IndexCompletion, LayerId, LayerState, StateRead};

use super::*;
use crate::handlers::xiu::RevisionMove;

fn state(revision: &str, writes: u64) -> LayerState {
    LayerState {
        layer: LayerId::new("/repo/.tessera/tessera.db"),
        recorded_revision: Some(revision.to_string()),
        writes,
        completion: IndexCompletion::Complete,
    }
}

fn answer(tail: &str) -> OneStateAnswer {
    OneStateAnswer::Answer { body: "Body".to_string(), tail: tail.to_string(), completeness: None, used: Vec::new() }
}

#[test]
fn one_state_text_with_folder_names_the_folders_revision_before_the_index_lines() {
    let moved = |head: Option<&str>| RevisionMove { recorded: "second".into(), head: head.map(str::to_string) };
    let rows = [
        (
            "moved head between Stale: and Index:",
            StateRead::Read { value: answer(""), states: vec![state("second", 1)] },
            vec!["src/x.rs"],
            moved(Some("first")),
            "Body\n\nStale: src/x.rs\nFolder: first\nIndex: second write 1",
        ),
        (
            "no head",
            StateRead::Read { value: answer(""), states: vec![state("second", 1)] },
            vec!["src/x.rs"],
            moved(None),
            "Body\n\nStale: src/x.rs\nFolder: no revision\nIndex: second write 1",
        ),
        (
            "no stale file",
            StateRead::Read { value: answer("\n\nnote"), states: vec![state("second", 1)] },
            vec![],
            moved(Some("first")),
            "Body\n\nnote\n\nFolder: first\nIndex: second write 1",
        ),
        (
            "two layers name the folder once",
            StateRead::Read { value: answer(""), states: vec![state("top", 3), state("base", 7)] },
            vec![],
            moved(Some("first")),
            "Body\n\nFolder: first\nIndex: top write 3\nIndex: base write 7",
        ),
        (
            "unsettled has no folder line",
            StateRead::Unsettled { states: vec![state("second", 5)] },
            vec![],
            moved(Some("first")),
            "May be missing edges: cut short by the index changing during all 3 reads\nIndex: second write 5",
        ),
    ];
    for (name, outcome, stale, moved, expected) in rows {
        let stale: Vec<String> = stale.into_iter().map(str::to_string).collect();
        assert_eq!(one_state_text_with_folder(outcome, &stale, Some(&moved)).content[0].text, expected, "{name}");
    }
}
