use crate::done::uncertainty::judge_confidence_doc;

/// Rule 51: `docs/lanes/resolve.md` lists each value with the method and case that give it, and says the score is
/// not a probability.
#[test]
fn zut_judge_confidence_doc() {
    let doc = |words: &str, rows: &str| {
        format!(
            "# Resolve\n\n## Confidence values\n\n{words}\n\n| # | Value | Method | Case | Rust file:line |\n\
             |---|---|---|---|---|\n{rows}\n## Next\n| 9 | 2.0 | x | y | z |\n"
        )
    };
    let words = "The score ranks edges. It is not a probability and is not calibrated.";
    let rows = "| 1 | 0.9 | Import | named import | a.rs:1 |\n| 2 | 0.7 / 0.4 | EM | name match | b.rs:2 |\n\
        | 3 | 0.95; 0.9 ×2 | Framework | routes | c.rs:3 |\n| 4 | rule | — | the higher wins | d.rs:4 |";
    for (case, text, shown, want) in [
        ("listed and said; the row past the section is not read", doc(words, rows), vec![0.4, 0.7, 0.9], (None, None)),
        ("a shown value not listed", doc(words, rows), vec![0.65], (Some(3), Some("0.65"))),
        ("no denial", doc("The score ranks edges.", rows), vec![], (Some(3), Some("not a probability"))),
        ("a value row without its method", doc(words, "| 1 | 0.9 | — | case | a.rs:1 |"), vec![], (Some(9), Some("a row lacks"))),
        ("a score above 1", doc(words, "| 1 | 1.5 | Import | case | a.rs:1 |"), vec![], (Some(9), Some("a row lacks"))),
        ("only rule rows", doc(words, "| 4 | rule | — | the higher wins | d.rs:4 |"), vec![], (Some(7), Some("no value"))),
        ("no section", "# Resolve\n".to_string(), vec![], (None, Some("no `## Confidence values` section"))),
    ] {
        let verdict = judge_confidence_doc(&text, &shown);
        assert_eq!((verdict.rule, verdict.answer.as_str(), verdict.line), (51, "docs/lanes/resolve.md", want.0), "{case}");
        let owner = if case == "no section" { "resolve docs/lanes/resolve.md" } else { "resolve docs/lanes/resolve.md:3" };
        assert_eq!(verdict.owner, owner, "{case}");
        match want.1 {
            None => assert_eq!(verdict.failure, None, "{case}"),
            Some(part) => assert!(verdict.failure.as_deref().is_some_and(|f| f.contains(part)), "{case}: {verdict:?}"),
        }
    }
}
