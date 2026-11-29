use crate::core_entry::CoreEntry;
use crate::core_verdict::CoreVerdict;
use crate::judge_core_answer::judge_core_answer;

fn e(symbol: &str, file: &str, line: u32) -> CoreEntry {
    CoreEntry { symbol: symbol.into(), file: file.into(), line }
}

#[test]
fn zut_judge_core_answer() {
    let differ = CoreVerdict::Differ { only_left: vec![e("a", "x.rs", 1)], only_right: vec![e("b", "x.rs", 2), e("c", "y.rs", 3)] };
    for (case, left, right, want) in [
        ("same entries, other wording", "**Search Results (1 found)**\n\n**T** (enum)\nt.swift:4\n",
            "**Results**\n\n**T** (enum)\nt.swift:4\n--- exit 0 ---\n", CoreVerdict::Same),
        ("text answers with no entries", "No results\n--- exit 0 ---\n", "\n--- exit 0 ---\n", CoreVerdict::NoEntries),
        ("two blank bodies", "\n--- exit 0 ---\n", "--- exit 1 ---\n", CoreVerdict::Same),
        ("different entries", "- a (function) - x.rs:1\n- k (function) - y.rs:9\n",
            "- k (function) - y.rs:9\n- c (function) - y.rs:3\n- b (function) - x.rs:2\n", differ),
    ] {
        assert_eq!(judge_core_answer(left, right), want, "{case}");
    }
}
