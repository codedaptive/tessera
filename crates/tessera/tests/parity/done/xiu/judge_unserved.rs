//! Done 11's answer rows for the tools beyond A1, A2 and A4: each answers the fixture's real answer
//! (SPEC-ting-xiu.md:17, :22-39).
use super::{
    imports_answer, inline_check_answer, judged, module_path_answer, orphaned_by_answer, parse_check_answer,
    reachable_answer, references_answer, XiuAnswers, XiuVerdict, SPEC_TOOLS,
};

/// A judge of one tool's answers, by its row id, with the spec lines it checks.
type Judge = (&'static str, &'static str, fn(&XiuAnswers) -> Result<String, String>);

const JUDGES: [Judge; 7] = [
    ("A3", ":17", parse_check_answer),
    ("B1", ":22-25", references_answer),
    ("B2", ":27-29", reachable_answer),
    ("B3", ":31", orphaned_by_answer),
    ("C1", ":35", module_path_answer),
    ("C2", ":36", imports_answer),
    ("C3", ":37-39", inline_check_answer),
];

/// `<ID>-answer` for A3, B1, B2, B3, C1, C2 and C3, in that order: FAIL `not listed` when `listed` lacks the tool
/// (done-11.sh then makes no call), else the row's judge on its cases.
pub fn judge_unserved(answers: &XiuAnswers, listed: &[String]) -> Vec<XiuVerdict> {
    JUDGES
        .iter()
        .filter_map(|&(row, spec_line, judge)| {
            let tool = SPEC_TOOLS.iter().find(|tool| tool.row == row)?;
            let result = if listed.iter().any(|name| name == tool.mcp_name) {
                judge(answers)
            } else {
                Err("not listed".to_string())
            };
            Some(judged(&format!("{row}-answer"), spec_line, tool.owner, result))
        })
        .collect()
}
