use ::store::{IndexCompletion, LayerId, LayerState};

use super::*;

fn state(path: &str, revision: Option<&str>, writes: u64) -> LayerState {
    LayerState {
        layer: LayerId::new(path),
        recorded_revision: revision.map(str::to_string),
        writes,
        completion: IndexCompletion::Incomplete,
    }
}

#[test]
fn the_index_state_array_names_each_layers_folder_revision_and_writes_top_first() {
    let rows = [
        ("no layers", vec![], "[]"),
        (
            "one layer",
            vec![state("/repo/.tessera/tessera.db", Some("abc123"), 4)],
            r#"[{"folder":"/repo","revision":"abc123","writes":4}]"#,
        ),
        (
            "no revision recorded",
            vec![state("/repo/.tessera/tessera.db", None, 0)],
            r#"[{"folder":"/repo","revision":null,"writes":0}]"#,
        ),
        (
            "empty revision",
            vec![state("/repo/.tessera/tessera.db", Some(""), 2)],
            r#"[{"folder":"/repo","revision":null,"writes":2}]"#,
        ),
        (
            "no grandparent",
            vec![state("/tessera.db", Some("r"), 1)],
            r#"[{"folder":"/","revision":"r","writes":1}]"#,
        ),
        (
            "two layers",
            vec![state("/wt/.tessera/tessera.db", Some("top"), 3), state("/main/.tessera/tessera.db", Some("base"), 7)],
            r#"[{"folder":"/wt","revision":"top","writes":3},{"folder":"/main","revision":"base","writes":7}]"#,
        ),
    ];
    for (name, states, expected) in rows {
        assert_eq!(serde_json::to_string(&index_state_json(&states)).unwrap(), expected, "{name}");
    }
}
