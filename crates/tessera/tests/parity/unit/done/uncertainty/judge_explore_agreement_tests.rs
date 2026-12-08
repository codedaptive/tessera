use std::collections::HashSet;

use crate::done::uncertainty::{judge_explore_agreement, SuspectEdges};

/// Rule 50: an edge suspects lists is marked where explore shows it; a low-confidence mark is below 0.8; name-only
/// is a call edge's mark. Suspects lists reenroll → save and push → reenroll.
#[test]
fn zut_judge_explore_agreement() {
    let names = [("reenroll", "save"), ("push", "reenroll")];
    let suspects = SuspectEdges {
        ids: HashSet::new(),
        names: names.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect(),
    };
    let answer = |calls: &str, references: &str| {
        format!("**Relationships**\n\n**calls:**\n{calls}\n**references:**\n{references}\n**Source Code**\n--- exit 0 ---\n")
    };
    for (case, text, want) in [
        (
            "listed edges marked",
            answer("- reenroll → save [name only] [low confidence 0.65]\n- push → reenroll [name only]\n- a → b", "- a → T"),
            None,
        ),
        ("a listed edge unmarked", answer("- a → b\n- reenroll → save", "- a → T"), Some((5, "reenroll → save"))),
        ("one marked line of a listed pair is enough", answer("- push → reenroll\n- push → reenroll [name only]", ""), None),
        ("low confidence at 0.8", answer("- a → b [low confidence 0.8]", ""), Some((4, "not below 0.8"))),
        ("name only on a reference", answer("- a → b", "- a → T [name only]"), Some((6, "references edge"))),
        (
            "a flow arrow of a listed edge, unmarked",
            "**Flow (call path among the symbols you queried)**\n1. reenroll (a.swift:1)\n   ↓ calls\n2. save (b.swift:2)\n"
                .to_string(),
            Some((3, "reenroll → save")),
        ),
    ] {
        let verdict = judge_explore_agreement("explore/q", &text, &suspects);
        assert_eq!((verdict.rule, verdict.answer.as_str()), (50, "explore/q"), "{case}");
        assert_eq!(verdict.owner, "tools crates/tool-support/src/queries_shared/mark_edge.rs:17");
        match want {
            None => assert_eq!(verdict.failure, None, "{case}"),
            Some((line, part)) => {
                assert_eq!(verdict.line, Some(line), "{case}");
                assert!(verdict.failure.as_deref().is_some_and(|f| f.contains(part)), "{case}: {verdict:?}");
            }
        }
    }
}
