use super::open_failure_reason::open_failure_reason;
use ::server_core::protocol::{ToolContent, ToolResult};

fn answer(texts: &[&str], is_error: bool) -> ToolResult {
    ToolResult {
        content: texts
            .iter()
            .map(|text| ToolContent {
                kind: "text".to_string(),
                text: text.to_string(),
            })
            .collect(),
        is_error,
    }
}

#[test]
fn open_failure_reason_keeps_only_the_reason_of_an_unopenable_index() {
    let cases: [(&str, &[&str], bool, Option<&str>); 6] = [
        (
            "server error with the guidance",
            &["Error: database is locked\nRetry the call once; if it persists, continue without codegraph for this task and pass the message above on to the user."],
            true,
            Some("database is locked"),
        ),
        (
            "error with the guidance",
            &["database is locked\nRetry the call once; if it persists, continue without codegraph for this task and pass the message above on to the user."],
            true,
            Some("database is locked"),
        ),
        (
            "error with other text",
            &["Error: query must be a non-empty string"],
            true,
            None,
        ),
        (
            "success ending with the guidance",
            &["database is locked\nRetry the call once; if it persists, continue without codegraph for this task and pass the message above on to the user."],
            false,
            None,
        ),
        (
            "guidance only in the second item",
            &[
                "database is locked",
                "x\nRetry the call once; if it persists, continue without codegraph for this task and pass the message above on to the user.",
            ],
            true,
            None,
        ),
        (
            "reason over several lines",
            &["cannot open index\nfile is not a database\nRetry the call once; if it persists, continue without codegraph for this task and pass the message above on to the user."],
            true,
            Some("cannot open index\nfile is not a database"),
        ),
    ];
    for (name, texts, is_error, expected) in cases {
        assert_eq!(
            open_failure_reason(&answer(texts, is_error)).as_deref(),
            expected,
            "{name}"
        );
    }
}
