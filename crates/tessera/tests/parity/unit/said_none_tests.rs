use crate::said_none::said_none;

#[test]
fn zut_said_none() {
    let mut failures = Vec::new();
    for (case, text, want) in [
        ("no results", "No results found for \"x\"\n--- exit 0 ---\n", true),
        ("CLI glyph", "ℹ No results found for \"x\"\n--- exit 0 ---\n", true),
        ("ASCII glyph", "[i] No results found for \"x\"\n--- exit 0 ---\n", true),
        ("symbol not found", "Symbol \"x\" not found in the codebase\n--- exit 0 ---\n", true),
        ("empty array", "[]\n--- exit 0 ---\n", true),
        ("empty object", "{}\n--- exit 0 ---\n", true),
        ("object of empty arrays", "{\"callers\":[]}\n--- exit 0 ---\n", true),
        ("blast outside line", "blast radius ...\n\nno indexed dependents outside the changed files themselves\n--- exit 0 ---\n", true),
        ("blast focus line", "no indexed dependents inside this session's focus (src)\n--- exit 0 ---\n", true),
        ("search focus line", "No results inside this session's focus (src). Pass scope: \"repo\" to search the whole repository.\n--- exit 0 ---\n", true),
        ("no callers, with a note", "No callers found for \"x\"\n\n> note\n--- exit 0 ---\n", true),
        ("rule 47 none, complete", "No callers found in the index for \"x\"\n\nComplete.\n--- exit 0 ---\n", true),
        ("rule 47 none, missing edges", "No callers found in the index for \"x\"\n\nMay be missing edges: 2 unresolved references named x\n--- exit 0 ---\n", true),
        ("rule 47 none, CLI glyph", "ℹ No callers found in the index for \"x\"\n\nComplete.\n--- exit 0 ---\n", true),
        ("rule 47 none, exit 1", "No callers found in the index for \"x\"\n\nComplete.\n--- exit 1 ---\n", false),
        ("no callees", "No callees found for \"x\"\n--- exit 0 ---\n", true),
        ("blank", "\n--- exit 0 ---\n", true),
        ("unplaceable body", "unrecognised answer\n--- exit 0 ---\n", false),
        ("JSON listing an unreadable object", "[{\"x\":1}]\n--- exit 0 ---\n", false),
        ("no trailer", "No results found for \"x\"\n", false),
        ("non-zero exit", "--- exit 1 ---\n", false),
        ("stderr section, exit 1", "No results found for \"x\"\n--- stderr ---\nboom\n--- exit 1 ---\n", false),
    ] {
        let got = said_none(text);
        if got != want { failures.push(format!("{case}: got {got}, want {want}")); }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
