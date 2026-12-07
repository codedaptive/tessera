use ::store::{IndexCompletion, LayerId, LayerState};

use super::*;

fn state(path: &str, revision: &str, writes: u64) -> LayerState {
    LayerState {
        layer: LayerId::new(path),
        recorded_revision: Some(revision.to_string()),
        writes,
        completion: IndexCompletion::Complete,
    }
}

const COMPLETENESS: &str = r#"{
  "completeness": {
    "complete": false,
    "reasons": [
      {
        "kind": "cut-short",
        "detail": "cut short by the index changing during all 3 reads"
      }
    ]
  },"#;

#[test]
fn unsettled_json_is_the_cut_short_completeness_and_the_index_state() {
    let rows = [
        ("no layers", vec![], "\n  \"indexState\": []\n}"),
        (
            "one layer",
            vec![state("/repo/.tessera/tessera.db", "rev", 5)],
            r#"
  "indexState": [
    {
      "folder": "/repo",
      "revision": "rev",
      "writes": 5
    }
  ]
}"#,
        ),
        (
            "two layers",
            vec![state("/wt/.tessera/tessera.db", "top", 3), state("/main/.tessera/tessera.db", "base", 7)],
            r#"
  "indexState": [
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
  ]
}"#,
        ),
    ];
    for (name, states, index_state) in rows {
        assert_eq!(unsettled_json(&states), format!("{COMPLETENESS}{index_state}"), "{name}");
    }
}
