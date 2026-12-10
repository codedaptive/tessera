//! Done 11's `B3-answer`: what deleting src/other.rs::wrap leaves reached by nothing (SPEC-ting-xiu.md:31).
use serde_json::Value;

use super::{case_json, XiuAnswers};

/// `b3` (symbols `[src/other.rs::wrap]`) answers in rule 61's shape (docs/SPEC-codegraph-server-2026-10-30.md:306):
/// its top-level `orphaned` array holds an object whose `id` is `src/other.rs::helper` (wrap is its only caller) and
/// none whose `id` is `src/other.rs::wrap`. `ids` is the echo of the input set and is not graded, nor is any other
/// key; an `orphaned` entry that is not an object does not count.
pub fn orphaned_by_answer(answers: &XiuAnswers) -> Result<String, String> {
    let answer = case_json(answers, "b3")?;
    let ids: Vec<&str> = answer
        .get("orphaned")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.as_object()?.get("id")?.as_str())
        .collect();
    if ids.contains(&"src/other.rs::helper") && !ids.contains(&"src/other.rs::wrap") {
        Ok("src/other.rs::helper orphaned".into())
    } else {
        Err(format!("orphaned does not name helper alone without the input wrap: {answer}"))
    }
}
