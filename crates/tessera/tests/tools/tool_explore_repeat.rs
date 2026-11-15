//! Direct repeated calls of explore re-serve their source. A call carries no session history, so nothing is
//! "already sent earlier", and an edit between two calls shows the bytes on disk.
use serde_json::json;

use super::indexed_repo::IndexedRepo;
use super::tool_explore_calls::explore;

const ALPHA: &str = "export function alphaFlow() { return 1; }\n";

#[test]
fn rit_repeated_direct_calls_re_serve_the_same_source_every_time() {
    let repo = IndexedRepo::new("explore-repeat", &[("src/a.ts", ALPHA)]);
    let first = explore(&repo, json!({"query":"alphaFlow"}));
    let second = explore(&repo, json!({"query":"alphaFlow"}));
    assert!(
        first.contains("1\texport function alphaFlow() { return 1; }"),
        "{first}"
    );
    assert_eq!(second, first);
    assert!(!second.contains("Already sent earlier"), "{second}");
}

#[test]
fn rit_an_edit_between_calls_re_serves_the_new_bytes_from_disk() {
    let repo = IndexedRepo::new("explore-edit", &[("src/a.ts", ALPHA)]);
    let before = explore(&repo, json!({"query":"alphaFlow"}));
    assert!(
        before.contains("1\texport function alphaFlow() { return 1; }"),
        "{before}"
    );
    std::fs::write(
        repo.root().join("src/a.ts"),
        "// changed after index\nexport function alphaFlow() { return 99; }\n",
    )
    .unwrap();
    let after = explore(&repo, json!({"query":"alphaFlow"}));
    assert!(
        after.contains("1\t// changed after index\n2\texport function alphaFlow() { return 99; }"),
        "{after}"
    );
    assert!(!after.contains("return 1;"), "{after}");
    assert!(!after.contains("Already sent earlier"), "{after}");
}
