//! `read_node_args`: read `codegraph_node`'s arguments as the fork does.

use serde_json::{Map, Value};

use super::node_args::NodeArgs;

/// The arguments of one call with the fork's `typeof` tests: text arguments only when they are strings, numbers
/// only when they are JSON numbers above 0 (`offset` and `limit` cut down to whole numbers, `line` as given), and
/// the two flags only when exactly `true`.
pub fn read_node_args(args: &Map<String, Value>) -> NodeArgs {
    let text = |key: &str| {
        args.get(key)
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or("")
    };
    let positive = |key: &str| args.get(key).and_then(Value::as_f64).filter(|n| *n > 0.0);
    let whole = |key: &str| positive(key).map(|n| n.floor() as usize);
    let flag = |key: &str| args.get(key) == Some(&Value::Bool(true));
    NodeArgs {
        symbol: text("symbol").to_string(),
        file: Some(text("file"))
            .filter(|f| !f.is_empty())
            .map(str::to_string),
        line: positive("line"),
        offset: whole("offset"),
        limit: whole("limit"),
        include_code: flag("includeCode"),
        symbols_only: flag("symbolsOnly"),
    }
}
