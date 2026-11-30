//! `orphans_text_args`: the parsed `<program> orphans` options as `orphans_text`'s arguments (fork
//! orphans/extension.ts:57).

use super::orphans_cli_args::OrphansCliArgs;
use ::tool_orphans::handlers::orphans::OrphansArgs;

/// `base` as given (an empty string included; absent when `--base` was not given) and `format`: `json` with
/// `--json`, else `text`. `--path` chooses the index, so it is not an argument of `orphans_text`.
pub(crate) fn orphans_text_args(args: &OrphansCliArgs) -> OrphansArgs {
    OrphansArgs { base: args.base.clone(), format: Some(if args.json { "json" } else { "text" }.to_string()) }
}
