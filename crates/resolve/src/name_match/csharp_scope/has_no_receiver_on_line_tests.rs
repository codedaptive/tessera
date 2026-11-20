//! Fork `hasNoReceiverOnLine` / `readNoReceiverOnLine` (`name-matcher.ts:8828-8851`).

use super::has_no_receiver_on_line::has_no_receiver_on_line;
use crate::name_match::ExactNameMemo;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::uref;
use ::shared::{EdgeKind, Language};

fn no_receiver(line: &str, name: &str, column: u32) -> bool {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.cs", &format!("// first\n{line}\n"));
    let mut r = uref("caller", name, EdgeKind::Calls.into(), "a.cs", Language::Csharp, 2);
    r.column = column;
    has_no_receiver_on_line(&r, &ctx, &ExactNameMemo::default())
}

#[test]
fn csharp_name_at_its_column_without_a_dot_has_no_receiver() {
    assert!(no_receiver("    Helper();", "Helper", 4));
    assert!(!no_receiver("    other.Helper();", "Helper", 10));
    assert!(!no_receiver("    other. Helper();", "Helper", 11));
}

#[test]
fn csharp_column_at_the_name_end_or_elsewhere_finds_the_call() {
    // The column after the name (8846).
    assert!(!no_receiver("x.Helper()", "Helper", 8));
    // Neither: the first `name(` not inside a longer name (8847), case aside.
    assert!(no_receiver("var a = MyHelper(); helper ();", "Helper", 0));
    assert!(!no_receiver("var a = b.HELPER(1);", "Helper", 0));
}

#[test]
fn csharp_unicode_lowercase_matches_at_the_column() {
    assert!(no_receiver("äRGER();", "Ärger", 0));
}

#[test]
fn csharp_lowercase_expansion_uses_lowered_index_on_original_line() {
    // The fork finds index 4 in the lowered line, then slices the original at 4.
    assert!(no_receiver("İx.Helper()", "Helper", 3));
}

#[test]
fn csharp_lowercase_does_not_case_fold_sharp_s() {
    assert!(!no_receiver("STRASSE();", "Straße", 0));
}

#[test]
fn csharp_unicode_lowercase_match_behind_dot_has_a_receiver() {
    // Column 11 is the dotted `äRGER`; ASCII lowering misses it there and finds the bare `Ärger(` at 0 instead.
    assert!(!no_receiver("Ärger(); x.äRGER();", "Ärger", 11));
}

#[test]
fn csharp_name_missing_from_its_line_is_a_chain_link() {
    assert!(!no_receiver("    .Select(x)", "Helper", 4));
}

#[test]
fn csharp_unreadable_line_counts_as_no_receiver() {
    let r = uref("caller", "Helper", EdgeKind::Calls.into(), "missing.cs", Language::Csharp, 2);
    assert!(has_no_receiver_on_line(&r, &MemoryContext::default(), &ExactNameMemo::default()));
}

#[test]
fn csharp_receiver_answer_is_kept_per_site() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("a.cs", "other.Helper();\n");
    let mut r = uref("caller", "Helper", EdgeKind::Calls.into(), "a.cs", Language::Csharp, 1);
    r.column = 6;
    let memo = ExactNameMemo::default();
    assert!(!has_no_receiver_on_line(&r, &ctx, &memo));
    memo.files.lock().unwrap().clear();
    ctx.add_file("a.cs", "Helper();\n");
    assert!(!has_no_receiver_on_line(&r, &ctx, &memo));
}
