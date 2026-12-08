use super::xiu_state_lines::xiu_state_lines;
use serde_json::json;

#[test]
fn zut_xiu_state_lines() {
    let rows = [
        (vec![], json!({"file": "a.ts"}), ""),
        (vec!["a.ts", "b.ts"], json!({}), "Stale: a.ts\nStale: b.ts\n"),
        (vec!["a.ts", "a.ts"], json!({"staleFiles": ["a.ts", "c.ts"]}), "Stale: a.ts\nStale: c.ts\n"),
        (
            vec![],
            json!({"indexState": [
                {"folder": "/r", "revision": "abc123", "writes": 7},
                {"folder": "/r/w", "revision": null, "writes": 2},
                {"folder": "/r/x", "revision": "", "writes": 0}
            ]}),
            "Index: abc123 write 7\nIndex: no revision write 2\nIndex: no revision write 0\n",
        ),
        (
            vec!["a.ts"],
            json!({"staleFiles": ["b.ts"], "indexState": [{"folder": "/r", "revision": "r1", "writes": 3}]}),
            "Stale: a.ts\nStale: b.ts\nIndex: r1 write 3\n",
        ),
    ];
    for (stale, answer, want) in rows {
        let stale: Vec<String> = stale.into_iter().map(String::from).collect();
        assert_eq!(xiu_state_lines(&stale, &answer), want, "{stale:?} {answer}");
    }
}
