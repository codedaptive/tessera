//! Done 6 (b): the worktree answers, and they equal a fresh full index's answers of the same files.
use crate::done::Assertion;

use super::normalise_answer;

const OWNER: &str = "tools";
// The server's project opener: a root's index is opened here.
const SITE: &str = "crates/tool-support/src/project/open_indexed_project.rs:13";

/// Judges `answers`, each row (query name, the worktree's answer, the fresh index's answer) in lib.sh's capture form
/// (stdout, then `--- stderr ---` and stderr when any, then `--- exit <code> ---`).
/// "6b1": PASS when every worktree answer ends `--- exit 0 ---`; the evidence names each other query with its exit
/// line and its first stderr line, the worktree root written `<root>`.
/// "6b2": PASS when every row's two answers are equal once normalised (normalise_answer: each root written `<root>`,
/// each value that changes from run to run, such as a node's `updatedAt`, a token); the
/// evidence names the queries whose answers differ.
pub fn judge_answers(answers: &[(String, String, String)], worktree_root: &str, fresh_root: &str) -> Vec<Assertion> {
    let failed: Vec<String> = answers
        .iter()
        .filter(|(_, worktree, _)| !worktree.trim_end().ends_with("--- exit 0 ---"))
        .map(|(name, worktree, _)| {
            let exit = worktree.trim_end().lines().last().unwrap_or("");
            let stderr = worktree.lines().skip_while(|line| *line != "--- stderr ---").nth(1).unwrap_or("");
            format!("{name} ({exit} {})", normalise_answer(stderr, worktree_root).trim_end())
        })
        .collect();
    let differing: Vec<&str> = answers
        .iter()
        .filter(|(_, worktree, fresh)| {
            normalise_answer(worktree, worktree_root) != normalise_answer(fresh, fresh_root)
        })
        .map(|(name, _, _)| name.as_str())
        .collect();
    vec![
        assertion(
            "6b1",
            failed.is_empty(),
            format!("{} of {} worktree answers exit 0; failed: [{}]", answers.len() - failed.len(), answers.len(),
                failed.join("; ")),
        ),
        assertion(
            "6b2",
            differing.is_empty(),
            format!("{} of {} worktree answers equal the fresh index's; differing: [{}]",
                answers.len() - differing.len(), answers.len(), differing.join(", ")),
        ),
    ]
}

fn assertion(id: &str, pass: bool, evidence: String) -> Assertion {
    Assertion { id: id.into(), pass, evidence, owner: OWNER.into(), site: SITE.into() }
}
