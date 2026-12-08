//! `parse_xiu_cli_args`: the argument parser the Xiu commands share, Commander 14's rules over their options.

use super::super::commander_scan::commander_scan;
use super::xiu_cli_args::XiuCliArgs;
use super::xiu_form::XiuForm;

/// The declarations every Xiu command takes; one ending in `>` takes a value.
const JSON: &str = "--json";
const PATH: &str = "-p, --path <path>";

/// Reads the arguments after `form.command` with `commander_scan` (its error first: an unknown option or a missing
/// value); a repeated `--path` keeps its last value. Then no operand is `error: missing required argument
/// '<operand>'`, and more than one for a command that is not variadic is Commander's too-many-arguments line.
pub(crate) fn parse_xiu_cli_args(form: &XiuForm, args: &[String]) -> Result<XiuCliArgs, String> {
    let scan = commander_scan(&[PATH, JSON], args)?;
    match scan.positionals.len() {
        0 => return Err(format!("error: missing required argument '{}'", form.operand)),
        count if count > 1 && !form.variadic => {
            return Err(format!(
                "error: too many arguments for '{}'. Expected 1 argument but got {count}.",
                form.command
            ))
        }
        _ => {}
    }
    let mut parsed = XiuCliArgs { operands: scan.positionals, path: None, json: false };
    for (declaration, value) in scan.options {
        match declaration {
            PATH => parsed.path = value,
            _ => parsed.json = true,
        }
    }
    Ok(parsed)
}
