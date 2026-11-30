//! `parse_grep_args`: the `<program> grep` argument parser (fork grep-command.ts `parseArgs`).

use super::grep_cli_args::GrepCliArgs;
use std::slice::Iter;

/// Reads the arguments after `grep`. `--` makes every later token positional; `--in` and `--path` take their value
/// as `--flag=value` (an empty value included) or from the next token, `-p` from the next token; a long switch
/// ignores an `=value`; any other dash-led token longer than `-` is an unknown option. Exactly one positional is
/// the pattern. The error is the bare message (`missing <pattern>`): the caller prefixes `✗` and adds the usage.
pub(crate) fn parse_grep_args(args: &[String]) -> Result<GrepCliArgs, String> {
    let mut parsed = GrepCliArgs::default();
    let mut positional: Vec<&str> = Vec::new();
    let mut tokens = args.iter();
    while let Some(arg) = tokens.next() {
        if arg == "--" {
            positional.extend(tokens.by_ref().map(String::as_str));
            break;
        }
        let (flag, inline) = match arg.split_once('=') {
            Some((flag, value)) if arg.starts_with("--") => (flag, Some(value)),
            _ => (arg.as_str(), None),
        };
        match flag {
            "--in" => parsed.in_prefix = Some(value(inline, &mut tokens).ok_or("--in needs a path")?),
            "-p" | "--path" => {
                let root = value(inline, &mut tokens).ok_or_else(|| format!("{flag} needs a project root"))?;
                parsed.project_path = Some(root);
            }
            "--fixed" => parsed.fixed = true,
            "-i" | "--ignore-case" => parsed.ignore_case = true,
            "--strict" => parsed.strict = true,
            "--json" => parsed.json = true,
            _ if arg.starts_with('-') && arg.len() > 1 => return Err(format!("unknown option {arg}")),
            _ => positional.push(arg),
        }
    }
    match positional.as_slice() {
        [] => Err("missing <pattern>".into()),
        [pattern] => Ok(GrepCliArgs { pattern: (*pattern).to_string(), ..parsed }),
        many => Err(format!("one pattern only (got {})", many.len())),
    }
}

/// The flag's `=value` when it has one, else the next token (consumed).
fn value(inline: Option<&str>, tokens: &mut Iter<'_, String>) -> Option<String> {
    inline.map(str::to_string).or_else(|| tokens.next().cloned())
}
