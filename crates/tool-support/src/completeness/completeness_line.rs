//! `completeness_line`: an answer's completeness as one line of text.

use super::Completeness;

/// `Complete.` when no reason applies, else `May be missing edges: ` and each reason's detail joined with `; ` in
/// rule 46's order, stable within a kind (SPEC-codegraph-server rule 45). No trailing period or newline.
pub fn completeness_line(c: &Completeness) -> String {
    if c.is_complete() {
        return "Complete.".to_string();
    }
    let mut reasons: Vec<_> = c.reasons.iter().collect();
    reasons.sort_by_key(|reason| reason.kind);
    let details: Vec<&str> = reasons.iter().map(|reason| reason.detail.as_str()).collect();
    format!("May be missing edges: {}", details.join("; "))
}
