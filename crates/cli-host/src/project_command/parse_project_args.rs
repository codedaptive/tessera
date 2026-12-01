//! `parse_project_args`: the `project` command line, parsed as Commander 14 parses the fork's registration (fork
//! `src/extensions/host/extension.ts:35-72` at `4fdda779`), with `register` added (spec rule 11).

use super::project_args::ProjectArgs;
use super::project_help::project_help;
use ::builder::registry::ProjectKind;

const SUBCOMMANDS: [&str; 6] = ["list", "seed", "register", "pin", "unpin", "remove"];

/// What one pass of Commander's `parseOptions` leaves: the operands, the first unknown option with every token after
/// it, whether `-j`/`--json` was consumed, the last `--base` and `--kind` values, and the first value-option error.
struct Pass {
    operands: Vec<String>,
    unknown: Vec<String>,
    json: bool,
    base: Option<String>,
    kind: ProjectKind,
    value_error: Option<String>,
}

/// The arguments after `project`, read in two passes as Commander reads them: the project's own (it declares no
/// option, so the first `-`token sends it and the rest to the unknown list), then the chosen subcommand's on that
/// unknown list. `help [command]`, `-h` and `--help` give help; a bare `project` fails with the project's help, as
/// Commander prints it on stderr with exit 1. A leaf checks, in this order: help, the first missing or invalid
/// option value, an unknown option, a missing operand, too many operands, and for `register` a missing `--base`. An
/// `--` at the project level is dropped and ends option parsing.
pub(crate) fn parse_project_args(args: &[String]) -> ProjectArgs {
    let top = parse_options(args, None);
    let first = top.operands.first().map(String::as_str);
    match first {
        Some(leaf) if SUBCOMMANDS.contains(&leaf) => return parse_leaf(leaf, &top.operands[1..], &top.unknown),
        Some("help") => return help_command(top.operands.get(1).map(String::as_str)),
        _ => {}
    }
    if top.unknown.iter().any(|arg| is_help(arg)) {
        return ProjectArgs::Help(project_help(None));
    }
    match (first, top.unknown.first()) {
        (Some(name), _) => ProjectArgs::Fail(format!("error: unknown command '{name}'\n")),
        (None, Some(option)) => ProjectArgs::Fail(format!("error: unknown option '{option}'\n")),
        (None, None) => ProjectArgs::Fail(project_help(None)),
    }
}

/// `project help [command]`: a subcommand's help, the project's with no name, and the project's help as a failure
/// for a name that is no subcommand (Commander dispatches it, finds nothing, and prints help as an error).
fn help_command(name: Option<&str>) -> ProjectArgs {
    match name {
        None => ProjectArgs::Help(project_help(None)),
        Some(name) if SUBCOMMANDS.contains(&name) => ProjectArgs::Help(project_help(Some(name))),
        Some(_) => ProjectArgs::Fail(project_help(None)),
    }
}

/// The leaf `name` given the project level's operands after its name and its unknown list, which the leaf parses
/// again with its own options (`-j`/`--json` on `list`, `--base` and `--kind` on `register`).
fn parse_leaf(name: &str, operands: &[String], unknown: &[String]) -> ProjectArgs {
    let pass = parse_options(unknown, Some(name));
    let operands: Vec<&String> = operands.iter().chain(&pass.operands).collect();
    if pass.unknown.iter().any(|arg| is_help(arg)) {
        return ProjectArgs::Help(project_help(Some(name)));
    }
    if let Some(error) = pass.value_error {
        return ProjectArgs::Fail(error);
    }
    if let Some(option) = pass.unknown.first() {
        return ProjectArgs::Fail(format!("error: unknown option '{option}'\n"));
    }
    let expected = usize::from(name != "list");
    if operands.len() < expected {
        let argument = if name == "register" { "folder" } else { "path" };
        return ProjectArgs::Fail(format!("error: missing required argument '{argument}'\n"));
    }
    if operands.len() > expected {
        let plural = if expected == 1 { "" } else { "s" };
        return ProjectArgs::Fail(format!(
            "error: too many arguments for '{name}'. Expected {expected} argument{plural} but got {}.\n",
            operands.len()
        ));
    }
    let path = || operands[0].clone();
    match name {
        "seed" => ProjectArgs::Seed(path()),
        "register" => match pass.base {
            Some(base) => ProjectArgs::Register { folder: path(), base, kind: pass.kind },
            None => ProjectArgs::Fail("error: required option '--base <base>' not specified\n".into()),
        },
        "pin" => ProjectArgs::Pin(path()),
        "unpin" => ProjectArgs::Unpin(path()),
        "remove" => ProjectArgs::Remove(path()),
        _ => ProjectArgs::List { json: pass.json },
    }
}

/// Commander's `parseOptions` over `tokens` for the leaf named `leaf`, or for the project level when None. A leaf
/// takes a negative number as an operand (a command with subcommands takes it as an option); `list` declares
/// `-j`/`--json` and `register` its value options. A declared option is consumed even after an unknown one.
fn parse_options(tokens: &[String], leaf: Option<&str>) -> Pass {
    let mut pass = Pass {
        operands: Vec::new(),
        unknown: Vec::new(),
        json: false,
        base: None,
        kind: ProjectKind::Overlay,
        value_error: None,
    };
    let json_declared = leaf == Some("list");
    let mut to_unknown = false;
    let mut rest: Vec<String> = tokens.iter().rev().cloned().collect();
    while let Some(arg) = rest.pop() {
        if arg == "--" {
            // Ends option parsing; the marker itself is kept only on the unknown list, for the leaf's own pass.
            if to_unknown {
                pass.unknown.push(arg);
            }
            let dest = if to_unknown { &mut pass.unknown } else { &mut pass.operands };
            dest.extend(rest.drain(..).rev());
            break;
        }
        if json_declared && (arg == "-j" || arg == "--json") {
            pass.json = true;
            continue;
        }
        if json_declared && arg.len() > 2 && arg.starts_with("-j") {
            // A short group such as `-jX`: `-j` is taken and the rest is read again as `-X`.
            pass.json = true;
            rest.push(format!("-{}", &arg[2..]));
            continue;
        }
        if leaf == Some("register") && take_value_option(&mut pass, &arg, &mut rest) {
            continue;
        }
        to_unknown |= arg.len() > 1 && arg.starts_with('-') && !(leaf.is_some() && is_negative_number(&arg));
        if to_unknown { pass.unknown.push(arg) } else { pass.operands.push(arg) }
    }
    pass
}

/// `register`'s `--base` or `--kind`, as `--name V` or `--name=V` (`rest` holds the tokens after `arg`, last
/// first), set on `pass`; false when `arg` names neither. The value is the next token whatever it starts with,
/// except help, which leaves it missing. A repeated option's last value wins; the first missing or invalid value is
/// kept as the leaf's error.
fn take_value_option(pass: &mut Pass, arg: &str, rest: &mut Vec<String>) -> bool {
    let (given, inline) = arg.split_once('=').map_or((arg, None), |(name, value)| (name, Some(value.to_string())));
    let Some(name) = ["--base", "--kind"].into_iter().find(|known| *known == given) else { return false };
    let label = format!("{name} <{}>", &name[2..]);
    let value = inline.or_else(|| rest.pop_if(|next| !is_help(next)));
    let error = match (name, value.as_deref()) {
        (_, None) => Some(format!("error: option '{label}' argument missing\n")),
        ("--base", Some(_)) => {
            pass.base = value.clone();
            None
        }
        (_, Some("overlay")) => {
            pass.kind = ProjectKind::Overlay;
            None
        }
        (_, Some("index")) => {
            pass.kind = ProjectKind::Index;
            None
        }
        (_, Some(kind)) => Some(format!(
            "error: option '{label}' argument '{kind}' is invalid. Allowed choices are overlay, index.\n"
        )),
    };
    pass.value_error = pass.value_error.take().or(error);
    true
}

fn is_help(arg: &str) -> bool {
    arg == "-h" || arg == "--help"
}

/// Commander's negative number, `^-(\d+|\d*\.\d+)(e[+-]?\d+)?$`.
fn is_negative_number(arg: &str) -> bool {
    let digits = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let Some(number) = arg.strip_prefix('-') else { return false };
    let (mantissa, exponent) = match number.split_once('e') {
        Some((mantissa, exponent)) => (mantissa, Some(exponent)),
        None => (number, None),
    };
    let mantissa_ok = match mantissa.split_once('.') {
        Some((whole, fraction)) => (whole.is_empty() || digits(whole)) && digits(fraction),
        None => digits(mantissa),
    };
    let exponent_ok = exponent.is_none_or(|e| digits(e.strip_prefix(['+', '-']).unwrap_or(e)));
    mantissa_ok && exponent_ok
}
