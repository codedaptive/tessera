//! `parse_suspects_cli_args`: the `tessera suspects` argument parser, Commander 14's rules over the fork's option
//! declarations (fork resolution/extension.ts `registerSuspectsCommand`).

use super::suspects_cli_args::SuspectsCliArgs;

/// The fork's declarations; a declaration ending in `>` takes a value.
const DECLARATIONS: [&str; 4] = ["-p, --path <path>", "--json", "-l, --limit <n|all>", "-e, --edges <n>"];

/// Reads the arguments after `suspects`. A long option takes `--flag=value` or the next token; a short one an
/// attached value (`-l5`) or the next token, whatever it starts with. `--` makes every later token positional, as
/// is a token not starting with `-`, a lone `-` and a negative number. A missing value fails at once; otherwise the
/// first unknown option, then any positional, is the error, each worded as Commander words it.
pub(crate) fn parse_suspects_cli_args(args: &[String]) -> Result<SuspectsCliArgs, String> {
    let mut parsed = SuspectsCliArgs::default();
    let mut positionals = 0;
    let mut unknown: Option<&str> = None;
    let mut tokens = args.iter();
    while let Some(arg) = tokens.next() {
        if arg == "--" {
            positionals += tokens.len();
            break;
        }
        if !arg.starts_with('-') || arg == "-" || negative_number(arg) {
            positionals += 1;
            continue;
        }
        let (flag, attached) = split_option(arg);
        let declared = DECLARATIONS
            .iter()
            .find(|declaration| declaration.split_whitespace().any(|word| word.trim_end_matches(',') == flag));
        match declared {
            Some(declaration) if declaration.ends_with('>') => {
                let value = attached
                    .map(str::to_string)
                    .or_else(|| tokens.next().cloned())
                    .ok_or_else(|| format!("error: option '{declaration}' argument missing"))?;
                match flag {
                    "-p" | "--path" => parsed.path = Some(value),
                    "-l" | "--limit" => parsed.limit = Some(value),
                    _ => parsed.edges = Some(value),
                }
            }
            Some(_) if attached.is_none() => parsed.json = true,
            _ => {
                unknown.get_or_insert(arg);
            }
        }
    }
    if let Some(option) = unknown {
        return Err(format!("error: unknown option '{option}'"));
    }
    if positionals > 0 {
        return Err(format!(
            "error: too many arguments for 'suspects'. Expected 0 arguments but got {positionals}."
        ));
    }
    Ok(parsed)
}

/// A long option split at its first `=`; a short one after its first character, the rest its attached value.
fn split_option(arg: &str) -> (&str, Option<&str>) {
    if arg.starts_with("--") {
        return arg.split_once('=').map_or((arg, None), |(flag, value)| (flag, Some(value)));
    }
    let end = 1 + arg[1..].chars().next().map_or(0, char::len_utf8);
    (&arg[..end], Some(&arg[end..]).filter(|rest| !rest.is_empty()))
}

/// Commander's negative-number operand, `-\d*\.?\d+(e[+-]?\d+)?`: none of the declared options looks like one, so
/// such a token is a positional.
fn negative_number(arg: &str) -> bool {
    let Some(number) = arg.strip_prefix('-') else {
        return false;
    };
    let (mantissa, exponent) = number.split_once('e').map_or((number, None), |(m, e)| (m, Some(e)));
    let (whole, fraction) = mantissa.split_once('.').unwrap_or(("", mantissa));
    let exponent_ok = exponent.is_none_or(|e| digits(e.strip_prefix(['+', '-']).unwrap_or(e)));
    whole.bytes().all(|byte| byte.is_ascii_digit()) && digits(fraction) && exponent_ok
}

fn digits(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit())
}
