//! A navigation command's answer to a read that never settled (SPEC-codegraph-server rule 54): the
//! `cut-short` completeness and the last states seen, as the tools give them.

use super::unsettled_answer;
use ::store::{IndexCompletion, LayerId, LayerState};

#[test]
fn zut_unsettled_answer() {
    let states = [LayerState {
        layer: LayerId::new("/repo/.tessera/tessera.db"),
        recorded_revision: Some("abc".into()),
        writes: 3,
        completion: IndexCompletion::Complete,
    }];
    let detail = "cut short by the index changing during all 3 reads";
    let rows = [
        (false, format!("May be missing edges: {detail}\nIndex: abc write 3\n")),
        (
            true,
            format!(
                "{{\n  \"completeness\": {{\n    \"complete\": false,\n    \"reasons\": [\n      \
                 {{\n        \"kind\": \"cut-short\",\n        \"detail\": \"{detail}\"\n      \
                 }}\n    ]\n  }},\n  \"indexState\": [\n    {{\n      \"folder\": \"/repo\",\n\
                 \x20     \"revision\": \"abc\",\n      \"writes\": 3\n    }}\n  ]\n}}\n"
            ),
        ),
    ];
    for (json, expected) in rows {
        let mut out = Vec::new();
        assert_eq!(unsettled_answer(&states, json, &mut out), Ok(0), "json: {json}");
        assert_eq!(String::from_utf8(out).unwrap(), expected, "json: {json}");
    }
}
