//! The PARITY_REPORT markdown for a small comparison outcome, exactly: the header with the date, the Tessera commit
//! and the corpus commit when there is one; the per-tool table; each difference with its kind, K-28 tag, first
//! differing line, both differing lines and the first 3 lines of each answer; then the skipped list.
use crate::answer_key::AnswerKey;
use crate::answer_set::AnswerSet;
use crate::difference::Difference;
use crate::parity_outcome::ParityOutcome;
use crate::render_parity_report::render_parity_report;

fn outcome() -> ParityOutcome {
    let mut left = AnswerSet::new();
    let mut right = AnswerSet::new();
    left.insert(AnswerKey::new("callers", "a"), "x\ny\nz\nw\n".into());
    right.insert(AnswerKey::new("callers", "a"), "x\n".into());
    left.insert(AnswerKey::new("callers", "b"), "same\n".into());
    right.insert(AnswerKey::new("callers", "b"), "same\n".into());
    left.insert(AnswerKey::new("node", "n"), "n\n".into());
    ParityOutcome {
        left,
        right,
        differences: vec![(
            Difference::Differs {
                key: AnswerKey::new("callers", "a"),
                line: 2,
                left: "y".into(),
                right: String::new(),
            },
            Some("K-28 (unresolved references)"),
        )],
        known: Vec::new(),
        cli: Vec::new(),
        skipped: vec![(AnswerKey::new("node", "n"), "not served: --fresh".into())],
    }
}

const REPORT: &str = "# Parity report 2026-11-04

Tessera commit: 7e5457a
Corpus commit: c0ffee1

## Per tool

| tool | compared | equal | different | known | skipped | K-28 |
|---|---|---|---|---|---|---|
| callers | 2 | 1 | 1 | 0 | 0 | 1 |
| node | 0 | 0 | 0 | 0 | 1 | 0 |

## Differences (1)

### callers/a DIFFERS line 2 [K-28 (unresolved references)]

- left:  \"y\"
- right: \"\"

Left, first 3 lines:

```
x
y
z
```

Right, first 3 lines:

```
x
```

## Skipped (1)

- node/n: not served: --fresh
";

#[test]
fn render_parity_report_writes_the_exact_markdown_for_a_small_case() {
    assert_eq!(
        render_parity_report(&outcome(), "2026-11-04", "7e5457a", Some("c0ffee1")),
        REPORT
    );
}

#[test]
fn render_parity_report_places_the_cli_section_after_the_table() {
    let mut o = outcome();
    o.cli = vec![AnswerKey::new("callers", "a"), AnswerKey::new("callers", "b")];
    let got = render_parity_report(&o, "2026-11-04", "7e5457a", Some("c0ffee1"));
    assert!(got.contains("| node | 0 | 0 | 0 | 0 | 1 | 0 |\n\n## CLI to CLI (2)\n\n- callers/a\n- callers/b\n\n## Differences (1)\n"), "{got}");
}

#[test]
fn render_parity_report_marks_a_tagged_cli_difference_after_the_key() {
    let mut o = outcome();
    o.cli = vec![AnswerKey::new("callers", "a")];
    let got = render_parity_report(&o, "2026-11-04", "7e5457a", None);
    assert!(got.contains("\n### callers/a (cli) DIFFERS line 2 [K-28 (unresolved references)]\n"), "{got}");
}

#[test]
fn render_parity_report_marks_an_untagged_cli_difference_after_the_key() {
    let mut o = outcome();
    o.cli = vec![AnswerKey::new("callers", "a")];
    o.differences[0].1 = None;
    let got = render_parity_report(&o, "2026-11-04", "7e5457a", None);
    assert!(got.contains("\n### callers/a (cli) DIFFERS line 2\n"), "{got}");
}

#[test]
fn render_parity_report_without_a_corpus_commit_leaves_its_line_out() {
    let got = render_parity_report(&outcome(), "2026-11-04", "unknown", None);
    assert!(
        got.starts_with("# Parity report 2026-11-04\n\nTessera commit: unknown\n\n## Per tool\n"),
        "{got}"
    );
}

#[test]
fn render_parity_report_heads_an_untagged_difference_without_a_tag() {
    let mut o = outcome();
    o.differences[0].1 = None;
    let got = render_parity_report(&o, "2026-11-04", "7e5457a", None);
    assert!(
        got.contains("\n### callers/a DIFFERS line 2\n"),
        "no untagged heading in: {got}"
    );
    assert!(!got.contains("K-28 ("), "{got}");
}
