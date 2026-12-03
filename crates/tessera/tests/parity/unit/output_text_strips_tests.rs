//! The output text strips: Tessera's rule 45, 47 and 49 text normalises to the fork's answer, and nothing else
//! changes.
use crate::normalise_text::normalise_text;
use crate::output_text_strips::output_text_strips;

const ORPHANS_TESSERA: &str = concat!(
    "orphans — a1...HEAD (merge base a1)\n\n",
    "symbols with no callers found (1)\n- f (function) - src/a.rs:3\n\n",
    "symbols with no callers found unless the guess is right (0)\n\n",
    "excluded: test 1, implementation 0, constructor 0, entry 0\nadded symbols: 2\n",
    "checked: functions, methods and types; variables, constants and fields are not (their reads are under-edged)\n",
    "May be missing edges: 3 unresolved references named parse\n--- exit 0 ---\n",
);
const ORPHANS_FORK: &str = concat!(
    "orphans — a1...HEAD (merge base a1)\n\n",
    "orphaned (1)\n- f (function) - src/a.rs:3\n\n",
    "orphaned unless the guess is right (0)\n\n",
    "excluded: test 1, implementation 0, constructor 0, entry 0\nadded symbols: 2\n",
    "checked: functions, methods and types; variables, constants and fields are not (their reads are under-edged)\n",
    "--- exit 0 ---\n",
);
const ORPHANS_JSON_TESSERA: &str = concat!(
    "{\n  \"added\": 46,\n  \"orphans\": [],\n  \"searchUnread\": 0,\n",
    "  \"completeness\": {\n    \"complete\": false,\n    \"reasons\": [\n      {\n",
    "        \"kind\": \"unresolved\",\n        \"detail\": \"3 unresolved references named parse\"\n",
    "      }\n    ]\n  }\n}\n--- exit 0 ---\n",
);
const ORPHANS_JSON_FORK: &str = "{\n  \"added\": 46,\n  \"orphans\": [],\n  \"searchUnread\": 0\n}\n--- exit 0 ---\n";

#[test]
fn zut_output_text_strips_map_tesseras_output_text_to_the_forks() {
    let cases = [
        (
            "callers complete",
            "**Callers of dispatch (1 found)**\n\n- main (function) - src/main.rs:44\n\nComplete.\n--- exit 0 ---\n",
            "**Callers of dispatch (1 found)**\n\n- main (function) - src/main.rs:44\n--- exit 0 ---\n",
        ),
        (
            "callers may be missing",
            "**Callers of dispatch (1 found)**\n\n- main (function) - src/main.rs:44\n\nMay be missing edges: 3 unresolved references named parse; cut short by the limit of 20\n--- exit 0 ---\n",
            "**Callers of dispatch (1 found)**\n\n- main (function) - src/main.rs:44\n--- exit 0 ---\n",
        ),
        ("orphans text", ORPHANS_TESSERA, ORPHANS_FORK),
        ("orphans json", ORPHANS_JSON_TESSERA, ORPHANS_JSON_FORK),
        (
            "callers empty",
            "No callers found in the index for \"parse\"\n\nComplete.\n--- exit 0 ---\n",
            "No callers found for \"parse\"\n--- exit 0 ---\n",
        ),
        (
            "callers empty section",
            "**Callers of run — 2 distinct definitions (narrow with `file`)**\n\n### src/a.rs:1\n- (no callers found in the index)\n\nComplete.\n",
            "**Callers of run — 2 distinct definitions (narrow with `file`)**\n\n### src/a.rs:1\n- (no callers)\n",
        ),
        (
            "impact empty",
            "No impact found in the index for \"Q::run(\"a\") (src/a.rs:12)\"\n\nComplete.\n--- exit 0 ---\n",
            "**Impact: \"Q::run(\"a\") (src/a.rs:12)\" affects 0 symbols**\n--- exit 0 ---\n",
        ),
        (
            "explore marks",
            "- a → b [name only]\n- c → d [low confidence 0.42]\n- e → f [name only] [low confidence 0.5]\n",
            "- a → b\n- c → d\n- e → f\n",
        ),
        ("unmarked relationship", "- a → b\n", "- a → b\n"),
        ("brackets in a name", "- a → operator[]\n", "- a → operator[]\n"),
        ("mark text inside a name", "- a → arr[name only]\n", "- a → arr[name only]\n"),
        ("completeness word not alone", "x\nComplete. Done\n", "x\nComplete. Done\n"),
        ("quoted source", "  12\tlet x = \"[name only]\";\n", "  12\tlet x = \"[name only]\";\n"),
        ("fork-shaped orphans", ORPHANS_FORK, ORPHANS_FORK),
        ("fork-shaped json", ORPHANS_JSON_FORK, ORPHANS_JSON_FORK),
    ];
    let strips = output_text_strips();
    let mut failures = Vec::new();
    for (name, input, expected) in cases {
        let got = normalise_text(input, &strips);
        let again = normalise_text(&got, &strips);
        if got != expected || again != got {
            failures.push((name, got, again));
        }
    }
    assert_eq!(failures, vec![]);
}
