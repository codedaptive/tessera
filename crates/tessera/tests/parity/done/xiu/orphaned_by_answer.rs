//! Done 11's `B3-answer`: what deleting src/other.rs::wrap leaves reached by nothing (SPEC-ting-xiu.md:31).
use serde_json::Value;

use super::{answer_values, case_json, XiuAnswers};

/// `b3` (symbols `[src/other.rs::wrap]`) has an array value holding the string `src/other.rs::helper` (wrap is its only
/// caller), and no array value holds `src/other.rs::wrap`: the input is not an answer. The spec names no key, so any
/// top-level array counts.
pub fn orphaned_by_answer(answers: &XiuAnswers) -> Result<String, String> {
    let answer = case_json(answers, "b3")?;
    let holds = |id: &str| {
        answer_values(&answer).any(|value| value.as_array().is_some_and(|items| items.contains(&Value::from(id))))
    };
    if holds("src/other.rs::helper") && !holds("src/other.rs::wrap") {
        Ok("src/other.rs::helper orphaned".into())
    } else {
        Err(format!("not helper alone without the input wrap: {answer}"))
    }
}
