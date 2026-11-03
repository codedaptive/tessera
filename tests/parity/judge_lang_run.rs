//! Whether one language's run gives a usable answer set.
use crate::answer_json::answer_json;
use crate::lang_outcome::LangOutcome;

/// The outcome of one language from its run `state` (bin/lang-harness.sh writes it) and, for an answered run, the
/// text of its normalised `status/json` answer:
/// - `no-location` (LANG_TEST_DIR is missing) and `no-sample` (the sample is not at its commit): skipped;
/// - `index-failed`: failed;
/// - `no-golden` (a Tessera run with no fork golden to compare with): failed;
/// - `answered`: passed only when the index holds nodes and lists `indexed_as` among its languages (the language
///   the sample is for, or the file language that carries it: cfquery lives in cfml files). A sample that indexes
///   to nothing is a failure, not a pass;
/// - any other state: failed, naming it.
pub fn judge_lang_run(state: &str, status_json: Option<&str>, indexed_as: &str) -> LangOutcome {
    match state {
        "no-location" => LangOutcome::Skipped("LANG_TEST_DIR does not exist".into()),
        "no-sample" => LangOutcome::Skipped("the sample is not checked out at its commit".into()),
        "index-failed" => LangOutcome::Failed("the index build failed".into()),
        "no-golden" => LangOutcome::Failed("no fork golden to compare with".into()),
        "answered" => judge_status(status_json, indexed_as),
        other => LangOutcome::Failed(format!("unknown run state '{other}'")),
    }
}

fn judge_status(status_json: Option<&str>, indexed_as: &str) -> LangOutcome {
    let Some(status) = status_json.and_then(answer_json) else {
        return LangOutcome::Failed("no JSON status answer".into());
    };
    if status["nodeCount"].as_u64().unwrap_or(0) == 0 {
        return LangOutcome::Failed("the sample indexes to an empty graph".into());
    }
    let listed = status["languages"]
        .as_array()
        .is_some_and(|ls| ls.iter().any(|l| l == indexed_as));
    if !listed {
        return LangOutcome::Failed(format!("{indexed_as} is not among the indexed languages"));
    }
    LangOutcome::Passed
}
