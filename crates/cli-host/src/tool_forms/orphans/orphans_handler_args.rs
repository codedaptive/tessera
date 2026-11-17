//! `orphans_handler_args`: the parsed `tessera orphans` options as `handle_orphans`'s arguments (fork
//! orphans/extension.ts:57).

use super::orphans_cli_args::OrphansCliArgs;
use serde_json::{Map, Value};

/// `base` as given (an empty string included; absent when `--base` was not given) and `format`: `json` with
/// `--json`, else `text`. `--path` chooses the index, so it is not an argument of the handler.
pub(crate) fn orphans_handler_args(args: &OrphansCliArgs) -> Map<String, Value> {
    let mut handler_args = Map::new();
    if let Some(base) = &args.base {
        handler_args.insert("base".to_string(), Value::from(base.as_str()));
    }
    let format = if args.json { "json" } else { "text" };
    handler_args.insert("format".to_string(), Value::from(format));
    handler_args
}
