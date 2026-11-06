use ::tool_support::handlers::focus::SESSION_FOCUS_ARG;
use serde_json::{Map, Value};

pub(crate) fn explore_focus_note(
    args: &Map<String, Value>,
    prefixes: Option<&[String]>,
    dropped: bool,
) -> String {
    let Some(prefixes) = prefixes.filter(|_| dropped) else {
        return String::new();
    };
    let dirs = if prefixes.is_empty() {
        args.get(SESSION_FOCUS_ARG)
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect::<Vec<_>>()
            .join(", ")
    } else {
        prefixes.join(", ")
    };
    format!(" Results outside this session's focus ({dirs}) are left out; pass scope: \"repo\" to include them.")
}
