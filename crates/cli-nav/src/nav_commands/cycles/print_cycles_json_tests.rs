//! JSON formatting of empty and populated cycle reports, ending with their index state (SPEC-codegraph-server
//! rule 53).

use super::print_cycles_json;
use ::store::{IndexCompletion, LayerId, LayerState};

fn states() -> Vec<LayerState> {
    vec![LayerState {
        layer: LayerId::new("/repo/.tessera/tessera.db"),
        recorded_revision: Some("abc".to_string()),
        writes: 4,
        completion: IndexCompletion::Complete,
    }]
}

const STATE: &str = "\"indexState\": [\n    {\n      \"folder\": \"/repo\",\n      \"revision\": \"abc\",\n      \"writes\": 4\n    }\n  ]";
const GROUP: &str = "\"cycles\": [\n    [\n      \"src/a.ts\",\n      \"src/b.ts\"\n    ]\n  ]";

#[test]
fn zut_print_cycles_json() {
    let one = vec![vec!["src/a.ts".to_string(), "src/b.ts".to_string()]];
    let rows: Vec<(&str, &[Vec<String>], &[&str], String)> = vec![
        ("empty", &[], &[], format!("{{\n  \"count\": 0,\n  \"cycles\": [],\n  {STATE}\n}}\n")),
        ("one group", &one, &[], format!("{{\n  \"count\": 1,\n  {GROUP},\n  {STATE}\n}}\n")),
        ("one group stale", &one, &["src/a.ts"],
            format!("{{\n  \"count\": 1,\n  {GROUP},\n  {STATE},\n  \"staleFiles\": [\n    \"src/a.ts\"\n  ]\n}}\n")),
    ];
    for (name, cycles, stale, expected) in rows {
        let stale: Vec<String> = stale.iter().map(|path| (*path).to_string()).collect();
        let mut out = Vec::new();
        print_cycles_json(cycles, &states(), &stale, &mut out).unwrap();
        assert_eq!(String::from_utf8(out).unwrap(), expected, "{name}");
    }
}
