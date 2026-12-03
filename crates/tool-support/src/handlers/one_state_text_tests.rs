use ::server_core::protocol::ToolResult;
use ::store::{IndexCompletion, LayerId, LayerState, StateRead};

use super::*;
use crate::completeness::Completeness;

fn state(revision: Option<&str>, writes: u64, completion: IndexCompletion) -> LayerState {
    LayerState {
        layer: LayerId::new("/repo/.tessera/tessera.db"),
        recorded_revision: revision.map(str::to_string),
        writes,
        completion,
    }
}

fn answer(body: &str, tail: &str, completeness: Option<Completeness>) -> OneStateAnswer {
    OneStateAnswer::Answer { body: body.to_string(), tail: tail.to_string(), completeness, used: Vec::new() }
}

#[test]
fn one_state_text_ends_an_answer_with_its_completeness_and_index_lines() {
    let complete = || vec![state(Some("rev"), 2, IndexCompletion::Complete)];
    let rows = [
        (
            "failed answer as it is",
            StateRead::Read { value: OneStateAnswer::Failed(ToolResult::text("as it was")), states: complete() },
            vec![],
            "as it was",
        ),
        (
            "completeness line then index line",
            StateRead::Read { value: answer("Body", "\n\nnote", Some(Completeness::default())), states: complete() },
            vec![],
            "Body\n\nnote\n\nComplete.\nIndex: rev write 2",
        ),
        (
            "stale files without a completeness line",
            StateRead::Read { value: answer("Body", "", None), states: complete() },
            vec!["src/a.rs", "src/b.rs"],
            "Body\n\nStale: src/a.rs\nStale: src/b.rs\nIndex: rev write 2",
        ),
        (
            "no stale file and no completeness line",
            StateRead::Read { value: answer("Body", "\n\nnote", None), states: complete() },
            vec![],
            "Body\n\nnote\n\nIndex: rev write 2",
        ),
        (
            "unfinished layer and a stale file",
            StateRead::Read {
                value: answer("Body", "", Some(Completeness::default())),
                states: vec![state(None, 0, IndexCompletion::Unrecorded)],
            },
            vec!["src/a.rs"],
            "Body\n\nMay be missing edges: 1 file differs on disk from the index: src/a.rs; \
             the index's last build or sync did not finish\nStale: src/a.rs\nIndex: no revision write 0",
        ),
        (
            "two layers",
            StateRead::Read {
                value: answer("Body", "", None),
                states: vec![state(Some("top"), 3, IndexCompletion::Complete), state(Some("base"), 7, IndexCompletion::Complete)],
            },
            vec![],
            "Body\n\nIndex: top write 3\nIndex: base write 7",
        ),
        (
            "unsettled",
            StateRead::Unsettled { states: vec![state(Some("rev"), 5, IndexCompletion::Complete)] },
            vec![],
            "May be missing edges: cut short by the index changing during all 3 reads\nIndex: rev write 5",
        ),
    ];
    for (name, outcome, stale, expected) in rows {
        let stale: Vec<String> = stale.into_iter().map(str::to_string).collect();
        assert_eq!(one_state_text(outcome, &stale).content[0].text, expected, "{name}");
    }
    let long = StateRead::Read { value: answer(&"x".repeat(20_000), "", Some(Completeness::default())), states: complete() };
    let text = one_state_text(long, &[]).content[0].text.clone();
    assert!(text.ends_with("x\n\n... (output truncated)\n\nComplete.\nIndex: rev write 2"), "the end is kept whole after the cut");
    assert_eq!(text.encode_utf16().count(), 15_024, "the body is cut to leave the end room");
    let stale = vec!["src/a.rs".to_string()];
    let long = StateRead::Read { value: answer(&"x".repeat(20_000), "", None), states: complete() };
    let text = one_state_text(long, &stale).content[0].text.clone();
    assert!(text.ends_with("x\n\n... (output truncated)\n\nStale: src/a.rs\nIndex: rev write 2"), "the Stale lines are kept after the cut");
    assert_eq!(text.encode_utf16().count(), 15_024, "the body is cut to leave the Stale lines room");
}
