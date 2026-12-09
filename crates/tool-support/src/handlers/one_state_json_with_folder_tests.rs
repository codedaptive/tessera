use ::store::{IndexCompletion, LayerId, LayerState, StateRead};

use super::one_state_json_with_folder::one_state_json_with_folder;
use super::xiu::RevisionMove;
use super::OneStateAnswer;

fn read() -> StateRead<OneStateAnswer> {
    StateRead::Read {
        value: OneStateAnswer::Answer {
            body: "{\n  \"a\": 1\n}".to_string(),
            tail: String::new(),
            completeness: None,
            used: Vec::new(),
        },
        states: vec![LayerState {
            layer: LayerId::new("/repo/.tessera/tessera.db"),
            recorded_revision: Some("pin".to_string()),
            writes: 1,
            completion: IndexCompletion::Complete,
        }],
    }
}

const INDEX_STATE: &str = r#"  "indexState": [
    {
      "folder": "/repo",
      "revision": "pin",
      "writes": 1
    }
  ]"#;

#[test]
fn one_state_json_with_folder_puts_folder_revision_right_after_index_state() {
    let moved = |head: Option<&str>| RevisionMove { recorded: "pin".to_string(), head: head.map(str::to_string) };
    let stale_files = ",\n  \"staleFiles\": [\n    \"src/x.rs\"\n  ]";
    let rows = [
        (
            "moved with a head",
            Some(moved(Some("old"))),
            vec![],
            format!("{{\n  \"a\": 1,\n{INDEX_STATE},\n  \"folderRevision\": \"old\"\n}}"),
        ),
        (
            "moved with no head is null",
            Some(moved(None)),
            vec![],
            format!("{{\n  \"a\": 1,\n{INDEX_STATE},\n  \"folderRevision\": null\n}}"),
        ),
        ("no move has no key", None, vec![], format!("{{\n  \"a\": 1,\n{INDEX_STATE}\n}}")),
        (
            "staleFiles after folderRevision",
            Some(moved(Some("old"))),
            vec!["src/x.rs"],
            format!("{{\n  \"a\": 1,\n{INDEX_STATE},\n  \"folderRevision\": \"old\"{stale_files}\n}}"),
        ),
        (
            "no move with a stale file",
            None,
            vec!["src/x.rs"],
            format!("{{\n  \"a\": 1,\n{INDEX_STATE}{stale_files}\n}}"),
        ),
    ];
    for (name, moved, stale, expected) in rows {
        let stale: Vec<String> = stale.into_iter().map(str::to_string).collect();
        assert_eq!(one_state_json_with_folder(read(), &stale, moved.as_ref()).content[0].text, expected, "{name}");
    }
}
