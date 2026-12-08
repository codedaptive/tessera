use std::path::Path;

use ::server_core::protocol::ToolResult;
use ::store::{IndexCompletion, LayerId, LayerState, StateRead};

use super::*;
use crate::handlers::{one_state_json, one_state_text};

fn state(path: &str, revision: Option<&str>, writes: u64) -> LayerState {
    LayerState {
        layer: LayerId::new(path),
        recorded_revision: revision.map(str::to_string),
        writes,
        completion: IndexCompletion::Complete,
    }
}

const GUIDANCE: &str = "The index layer for /wt is being brought up to date over its base's new revision base, so it \
                        has no answer yet: call again shortly.";

const NO_REVISION_GUIDANCE: &str = "The index layer for /wt is being brought up to date over its base's new revision, \
                                    so it has no answer yet: call again shortly.";

const INDEX_STATE: &str = r#"  "indexState": [
    {
      "folder": "/wt",
      "revision": "top",
      "writes": 3
    },
    {
      "folder": "/main",
      "revision": "base",
      "writes": 7
    }
  ]"#;

#[test]
fn stale_layer_answer_is_the_catch_up_guidance_with_the_stacks_state() {
    type Render = fn(StateRead<OneStateAnswer>, &[String]) -> ToolResult;
    let rows: [(&str, Option<&str>, bool, Render, String); 6] = [
        (
            "judged text",
            Some("base"),
            true,
            one_state_text,
            format!(
                "{GUIDANCE}\n\nMay be missing edges: query not run: the index layer for /wt is being brought up to \
                 date over its base's new revision base\nIndex: top write 3\nIndex: base write 7"
            ),
        ),
        (
            "unjudged text",
            Some("base"),
            false,
            one_state_text,
            format!("{GUIDANCE}\n\nIndex: top write 3\nIndex: base write 7"),
        ),
        (
            "judged json",
            Some("base"),
            true,
            one_state_json,
            format!(
                "{{\n  \"message\": \"{GUIDANCE}\",\n  \"completeness\": {{\n    \"complete\": false,\n    \
                 \"reasons\": [\n      {{\n        \"kind\": \"not-run\",\n        \"detail\": \"query not run: the \
                 index layer for /wt is being brought up to date over its base's new revision base\"\n      }}\n    \
                 ]\n  }},\n{INDEX_STATE}\n}}"
            ),
        ),
        (
            "unjudged json",
            Some("base"),
            false,
            one_state_json,
            format!("{{\n  \"message\": \"{GUIDANCE}\",\n{INDEX_STATE}\n}}"),
        ),
        (
            "judged text, base with no revision",
            None,
            true,
            one_state_text,
            format!(
                "{NO_REVISION_GUIDANCE}\n\nMay be missing edges: query not run: the index layer for /wt is being \
                 brought up to date over its base's new revision\nIndex: top write 3\nIndex: no revision write 7"
            ),
        ),
        (
            "unjudged text, base with an empty revision",
            Some(""),
            false,
            one_state_text,
            format!("{NO_REVISION_GUIDANCE}\n\nIndex: top write 3\nIndex: no revision write 7"),
        ),
    ];
    for (name, base_revision, judged, render, expected) in rows {
        let states = vec![
            state("/wt/.tessera/tessera.db", Some("top"), 3),
            state("/main/.tessera/tessera.db", base_revision, 7),
        ];
        let answer = stale_layer_answer(Path::new("/wt"), states, judged);
        assert_eq!(render(answer, &[]).content[0].text, expected, "{name}");
    }
}
