use super::done_xiu_support::answers;
use crate::done::xiu::orphaned_by_answer;

#[test]
fn zut_orphaned_by_answer() {
    let mut failed = Vec::new();
    for (case, answer, ok) in [
        ("spec shape", r#"{"ids":["src/other.rs::wrap"],"orphaned":[{"id":"src/other.rs::helper","name":"helper","kind":"function","file":"src/other.rs","start_line":5,"end_line":7}],"files":[],"completeness":{"complete":false,"reasons":[]}}"#, true),
        ("bare string", r#"{"orphaned":["src/other.rs::helper"]}"#, false),
        ("another key", r#"{"would_orphan":[{"id":"src/other.rs::helper"}]}"#, false),
        ("input echoed", r#"{"ids":["src/other.rs::wrap"],"orphaned":[]}"#, false),
        ("input orphaned", r#"{"ids":["src/other.rs::wrap"],"orphaned":[{"id":"src/other.rs::helper"},{"id":"src/other.rs::wrap"}]}"#, false),
        // Only orphaned is graded; an input ID in another key is not an orphan.
        ("input elsewhere", r#"{"orphaned":[{"id":"src/other.rs::helper"}],"deleted":["src/other.rs::wrap"]}"#, true),
        ("nothing orphaned", r#"{"orphaned":[]}"#, false),
        ("not an array", r#"{"orphaned":{"id":"src/other.rs::helper"}}"#, false),
    ] {
        if std::panic::catch_unwind(|| {
            let set = answers(&[], &[("b3", answer)], &[]);
            let result = orphaned_by_answer(&set);
            assert_eq!(result.is_ok(), ok, "{case}: {result:?}");
            if ok { assert_eq!(result.unwrap(), "src/other.rs::helper orphaned", "{case}"); }
        }).is_err() { failed.push(case); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
