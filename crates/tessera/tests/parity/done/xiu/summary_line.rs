//! The Done 11 summary line, the last line of the report; the harness step prints it again after the report.
use super::{XiuOutcome, XiuVerdict};

/// `done-11: judged <n> requirements: <p> PASS, <f> FAIL, <r> by review; <d> diagnostic`, where `n` counts every row.
pub fn summary_line(verdicts: &[XiuVerdict]) -> String {
    let count = |outcome: XiuOutcome| verdicts.iter().filter(|verdict| verdict.outcome == outcome).count();
    format!(
        "done-11: judged {} requirements: {} PASS, {} FAIL, {} by review; {} diagnostic",
        verdicts.len(),
        count(XiuOutcome::Pass),
        count(XiuOutcome::Fail),
        count(XiuOutcome::ByReview),
        count(XiuOutcome::Diagnostic)
    )
}
