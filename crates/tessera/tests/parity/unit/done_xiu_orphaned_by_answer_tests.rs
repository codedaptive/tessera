use super::done_xiu_support::answers;
use crate::done::xiu::orphaned_by_answer;

#[test]
fn zut_orphaned_by_answer() {
    for (case, answer, ok) in [
        ("helper orphaned", r#"{"orphaned":["src/other.rs::helper"]}"#, true),
        ("helper under another key", r#"{"would_orphan":["src/other.rs::helper"],"count":1}"#, true),
        ("the input id echoed", r#"{"ids":["src/other.rs::wrap"]}"#, false),
        ("helper with the input id", r#"{"orphaned":["src/other.rs::helper","src/other.rs::wrap"]}"#, false),
        ("the input in a second array", r#"{"orphaned":["src/other.rs::helper"],"deleted":["src/other.rs::wrap"]}"#, false),
        ("nothing orphaned", r#"{"orphaned":[]}"#, false),
        ("helper as a bare string", r#"{"orphaned":"src/other.rs::helper"}"#, false),
    ] {
        let set = answers(&[], &[("b3", answer)], &[]);
        assert_eq!(orphaned_by_answer(&set).is_ok(), ok, "{case}");
    }
}
