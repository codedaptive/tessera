use super::render_orphans_answer::render_orphans_answer;
use crate::orphans::OrphansAnswer;
use crate::report::{OrphansOutput, OrphansReport};
use ::store::{IndexCompletion, LayerId, LayerState, StateRead};

fn state(db: &str, revision: Option<&str>, writes: u64, completion: IndexCompletion) -> LayerState {
    LayerState { layer: LayerId::new(db), recorded_revision: revision.map(str::to_string), writes, completion }
}

fn complete() -> Vec<LayerState> {
    vec![state("/repo/.tessera/tessera.db", Some("rev"), 2, IndexCompletion::Complete)]
}

fn report(json: bool) -> OrphansAnswer {
    let output = OrphansOutput {
        basis: "main...HEAD".into(),
        merge_base: "123456789".into(),
        report: OrphansReport::default(),
        ..Default::default()
    };
    OrphansAnswer::Report { output, json }
}

const HEAD: &str = "orphans — main...HEAD (merge base 1234567)\n\nsymbols with no callers found (0)\n\nsymbols with no callers found unless the guess is right (0)\n\nexcluded: test 0, implementation 0, constructor 0, entry 0\nadded symbols: 0\nchecked: functions, methods and types; variables, constants and fields are not (their reads are under-edged)\n";

#[test]
fn render_orphans_answer_ends_a_report_with_its_state() {
    let read_guidance = || OrphansAnswer::ReadGuidance { text: "✗ read guidance".into(), used: vec!["src/a.rs".into(), "src/b.rs".into()] };
    let rows: [(&str, StateRead<OrphansAnswer>, Vec<String>, bool, String); 12] = [
        (
            "guidance as it is, no index lines",
            StateRead::Read { value: OrphansAnswer::Guidance("✗ guidance".into()), states: complete() },
            vec!["src/a.rs".into()],
            false,
            "✗ guidance".into(),
        ),
        (
            "read guidance as text, no stale files",
            StateRead::Read { value: read_guidance(), states: complete() },
            vec![],
            false,
            "✗ read guidance\n\nIndex: rev write 2".into(),
        ),
        (
            "read guidance as json, no stale files",
            StateRead::Read { value: read_guidance(), states: complete() },
            vec![],
            true,
            "✗ read guidance\n\nIndex: rev write 2".into(),
        ),
        (
            "read guidance as text, stale lines before the index line",
            StateRead::Read { value: read_guidance(), states: complete() },
            vec!["src/a.rs".into(), "src/b.rs".into()],
            false,
            "✗ read guidance\n\nStale: src/a.rs\nStale: src/b.rs\nIndex: rev write 2".into(),
        ),
        (
            "read guidance as json, stale lines before the index lines of each layer",
            StateRead::Read {
                value: read_guidance(),
                states: vec![
                    state("/top/.tessera/tessera.db", Some("top"), 3, IndexCompletion::Complete),
                    state("/base/.tessera/tessera.db", None, 7, IndexCompletion::Complete),
                ],
            },
            vec!["src/a.rs".into()],
            true,
            "✗ read guidance\n\nStale: src/a.rs\nIndex: top write 3\nIndex: no revision write 7".into(),
        ),
        (
            "text report with stale files, stale lines between completeness and index",
            StateRead::Read { value: report(false), states: complete() },
            vec!["src/a.rs".into(), "src/b.rs".into()],
            false,
            format!("{HEAD}May be missing edges: 2 files differ on disk from the index: src/a.rs, src/b.rs\nStale: src/a.rs\nStale: src/b.rs\nIndex: rev write 2\n"),
        ),
        (
            "json report with stale files after indexState",
            StateRead::Read { value: report(true), states: complete() },
            vec!["src/a.rs".into()],
            true,
            "{\n  \"basis\": \"main...HEAD\",\n  \"mergeBase\": \"123456789\",\n  \"added\": 0,\n  \"orphans\": [],\n  \"guessed\": [],\n  \"excluded\": {\n    \"test\": 0,\n    \"implementation\": 0,\n    \"constructor\": 0,\n    \"entry\": 0\n  },\n  \"preImageUnread\": 0,\n  \"searchUnread\": 0,\n  \"completeness\": {\n    \"complete\": false,\n    \"reasons\": [\n      {\n        \"kind\": \"stale\",\n        \"detail\": \"1 file differs on disk from the index: src/a.rs\"\n      }\n    ]\n  },\n  \"indexState\": [\n    {\n      \"folder\": \"/repo\",\n      \"revision\": \"rev\",\n      \"writes\": 2\n    }\n  ],\n  \"staleFiles\": [\n    \"src/a.rs\"\n  ]\n}\n".into(),
        ),
        (
            "text report in its own format, index line after completeness",
            StateRead::Read { value: report(false), states: complete() },
            vec![],
            true,
            format!("{HEAD}Complete.\nIndex: rev write 2\n"),
        ),
        (
            "unfinished layer and a stale file",
            StateRead::Read {
                value: report(false),
                states: vec![state("/repo/.tessera/tessera.db", None, 0, IndexCompletion::Unrecorded)],
            },
            vec!["src/a.rs".into()],
            false,
            format!("{HEAD}May be missing edges: 1 file differs on disk from the index: src/a.rs; the index's last build or sync did not finish\nStale: src/a.rs\nIndex: no revision write 0\n"),
        ),
        (
            "json report, layers top first",
            StateRead::Read {
                value: report(true),
                states: vec![
                    state("/top/.tessera/tessera.db", Some("top"), 3, IndexCompletion::Complete),
                    state("/base/.tessera/tessera.db", None, 7, IndexCompletion::Complete),
                ],
            },
            vec![],
            false,
            "{\n  \"basis\": \"main...HEAD\",\n  \"mergeBase\": \"123456789\",\n  \"added\": 0,\n  \"orphans\": [],\n  \"guessed\": [],\n  \"excluded\": {\n    \"test\": 0,\n    \"implementation\": 0,\n    \"constructor\": 0,\n    \"entry\": 0\n  },\n  \"preImageUnread\": 0,\n  \"searchUnread\": 0,\n  \"completeness\": {\n    \"complete\": true,\n    \"reasons\": []\n  },\n  \"indexState\": [\n    {\n      \"folder\": \"/top\",\n      \"revision\": \"top\",\n      \"writes\": 3\n    },\n    {\n      \"folder\": \"/base\",\n      \"revision\": null,\n      \"writes\": 7\n    }\n  ]\n}\n".into(),
        ),
        (
            "unsettled as text",
            StateRead::Unsettled { states: complete() },
            vec![],
            false,
            "May be missing edges: cut short by the index changing during all 3 reads\nIndex: rev write 2\n".into(),
        ),
        (
            "unsettled as json",
            StateRead::Unsettled { states: complete() },
            vec![],
            true,
            "{\n  \"completeness\": {\n    \"complete\": false,\n    \"reasons\": [\n      {\n        \"kind\": \"cut-short\",\n        \"detail\": \"cut short by the index changing during all 3 reads\"\n      }\n    ]\n  },\n  \"indexState\": [\n    {\n      \"folder\": \"/repo\",\n      \"revision\": \"rev\",\n      \"writes\": 2\n    }\n  ]\n}\n".into(),
        ),
    ];
    let mut failures = Vec::new();
    for (label, outcome, stale, json, expected) in rows {
        let actual = render_orphans_answer(outcome, &stale, json);
        if actual != expected {
            failures.push(format!("{label}:\n  expected {expected:?}\n  actual   {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
