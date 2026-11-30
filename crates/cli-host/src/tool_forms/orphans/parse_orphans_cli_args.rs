//! `parse_orphans_cli_args`: the `<program> orphans` argument parser, Commander 14's rules over the fork's option
//! declarations (fork orphans/extension.ts:41-43).

use super::super::commander_options::commander_options;
use super::orphans_cli_args::OrphansCliArgs;

/// The fork's declarations; one ending in `>` takes a value.
const BASE: &str = "-b, --base <ref>";
const JSON: &str = "--json";
const PATH: &str = "-p, --path <path>";

/// Reads the arguments after `orphans` by `commander_options`'s rules; a repeated option keeps its last value.
/// `--base` is not required here: `orphans_command` refuses a missing or empty one with `base_required`'s line.
pub(crate) fn parse_orphans_cli_args(args: &[String]) -> Result<OrphansCliArgs, String> {
    let mut parsed = OrphansCliArgs::default();
    for (declaration, value) in commander_options(&[BASE, JSON, PATH], "orphans", args)? {
        match declaration {
            BASE => parsed.base = value,
            PATH => parsed.path = value,
            _ => parsed.json = true,
        }
    }
    Ok(parsed)
}
