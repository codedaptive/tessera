//! The `tessera botlink` command line.

use super::{local_socket_address, parse_call_arguments, BotRequest, BotVerb};

/// The forms the command takes, quoted in each usage error.
const USAGE: &str =
    "usage: tessera botlink ping | list | call <tool> ['<json object>'] [--args '<json object>'] \
[--<key> <value>]... | rpc ['<json-rpc frame>'], each with an optional --socket <socket path>";

/// The request `args` (after `botlink`) make, or the usage error to exit 64 with. The first token is the
/// operation (`ping`, `list`, `call`, `rpc`); `--socket <path>` (or `--socket=<path>`) may come anywhere after
/// it, at most once, and must name a local Unix socket (`local_socket_address`); `--http` is refused anywhere
/// (`take_socket`). `ping` and `list` take nothing
/// else; `call` takes the tool name and its arguments (`parse_call_arguments`); `rpc` takes at most one frame
/// (none: read from stdin). Everything is checked here, before anything connects.
pub fn parse_bot_args(args: &[String]) -> Result<BotRequest, String> {
    let Some((verb, rest)) = args.split_first() else {
        return Err(format!("botlink needs an operation. {USAGE}"));
    };
    let (socket, rest) = take_socket(rest)?;
    let unexpected =
        |token: &String| format!("unexpected argument '{token}' for 'botlink {verb}'. {USAGE}");
    let verb = match verb.as_str() {
        "ping" | "list" => {
            if let Some(token) = rest.first() {
                return Err(unexpected(token));
            }
            if verb == "ping" {
                BotVerb::Ping
            } else {
                BotVerb::List
            }
        }
        "call" => match rest.split_first() {
            Some((tool, tokens)) if !tool.starts_with("--") => BotVerb::Call {
                tool: tool.clone(),
                arguments: parse_call_arguments(tokens)?,
            },
            _ => return Err(format!("'botlink call' needs a tool name. {USAGE}")),
        },
        "rpc" => match rest.as_slice() {
            [] => BotVerb::Rpc { frame: None },
            [frame] if !frame.starts_with("--") => BotVerb::Rpc {
                frame: Some(frame.clone()),
            },
            [frame] => return Err(unexpected(frame)),
            [_, extra, ..] => return Err(unexpected(extra)),
        },
        other => return Err(format!("unknown botlink operation '{other}'. {USAGE}")),
    };
    let socket = match socket {
        None => None,
        Some(raw) => Some(local_socket_address(&raw).ok_or_else(|| {
            format!(
                "'--socket' must be the path of a local Unix socket (an absolute path, or unix:<absolute \
                 path>): botlink talks only to the Tessera server on this machine; got '{raw}'"
            )
        })?),
    };
    Ok(BotRequest { verb, socket })
}

/// The raw `--socket` value among `tokens`, and the tokens without it. `--http`, mootx01's address option, is
/// refused wherever it appears (even among a call's `--key value` pairs, where it would otherwise pass as a
/// tool argument while the call went ahead): Tessera's server has no HTTP listener, so an agent that names
/// one must hear so, and nothing may connect.
fn take_socket(tokens: &[String]) -> Result<(Option<String>, Vec<String>), String> {
    let mut socket = None;
    let mut rest = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        let token = &tokens[i];
        if token == "--http" || token.starts_with("--http=") {
            return Err(
                "'--http' is not supported: botlink talks only to the Tessera server on this machine, which \
                 listens on a local Unix socket, not HTTP (name one with --socket <socket path>)"
                    .to_string(),
            );
        }
        let value = if token == "--socket" {
            i += 1;
            Some(tokens.get(i).ok_or("'--socket' needs a value")?.clone())
        } else {
            token.strip_prefix("--socket=").map(str::to_string)
        };
        match value {
            Some(_) if socket.is_some() => return Err("'--socket' was given twice".to_string()),
            Some(value) => socket = Some(value),
            None => rest.push(token.clone()),
        }
        i += 1;
    }
    Ok((socket, rest))
}
