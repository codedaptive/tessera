//! The `<program> botlink` command line.

use super::{local_socket_address, parse_call_arguments, BotHttp, BotRequest, BotVerb, LocalHttpUrl};
use ::shared::PROGRAM_NAME;
use std::path::PathBuf;

/// The request `args` (after `botlink`) make, or the usage error to exit 64 with. The first token is the
/// operation (`ping`, `list`, `call`, `rpc`); after it, anywhere and at most once, comes either `--socket
/// <path>` (or `--socket=<path>`), which must name a local socket path or pipe name (`local_socket_address`), or
/// `--http [<url>]` (or `--http=<url>`), which must name the server on this machine (`LocalHttpUrl::parse`); never both
/// (`take_address`). `ping` and `list` take nothing else; `call` takes the tool name and its arguments
/// (`parse_call_arguments`); `rpc` takes at most one frame (none: read from stdin). Everything is checked here,
/// before anything connects.
pub fn parse_bot_args(args: &[String]) -> Result<BotRequest, String> {
    let usage = format!(
        "usage: {PROGRAM_NAME} botlink ping | list | call <tool> ['<json object>'] [--args '<json object>'] \
[--<key> <value>]... | rpc ['<json-rpc frame>'], each with an optional --socket <socket path> or --http [<url>]"
    );
    let Some((verb, rest)) = args.split_first() else {
        return Err(format!("botlink needs an operation. {usage}"));
    };
    let (socket, http, rest) = take_address(rest)?;
    let unexpected =
        |token: &String| format!("unexpected argument '{token}' for 'botlink {verb}'. {usage}");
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
            _ => return Err(format!("'botlink call' needs a tool name. {usage}")),
        },
        "rpc" => match rest.as_slice() {
            [] => BotVerb::Rpc { frame: None },
            [frame] if !frame.starts_with("--") => BotVerb::Rpc {
                frame: Some(frame.clone()),
            },
            [frame] => return Err(unexpected(frame)),
            [_, extra, ..] => return Err(unexpected(extra)),
        },
        other => return Err(format!("unknown botlink operation '{other}'. {usage}")),
    };
    let (socket, http) = checked_address(socket, http)?;
    Ok(BotRequest { verb, socket, http })
}

/// The raw `--socket` value and the raw `--http` choice among `tokens` (`Some(None)`: `--http` with no URL),
/// and the tokens without them. They are taken wherever they appear, even among a call's `--key value` pairs,
/// where they would otherwise pass as tool arguments.
#[allow(clippy::type_complexity)]
fn take_address(
    tokens: &[String],
) -> Result<(Option<String>, Option<Option<String>>, Vec<String>), String> {
    let mut socket = None;
    let mut http = None;
    let mut rest = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if let Some((value, used)) = http_at(tokens, i) {
            if http.replace(value).is_some() {
                return Err("'--http' was given twice".to_string());
            }
            i += used;
        } else if let Some((value, used)) = socket_at(tokens, i)? {
            if socket.replace(value).is_some() {
                return Err("'--socket' was given twice".to_string());
            }
            i += used;
        } else {
            rest.push(tokens[i].clone());
            i += 1;
        }
    }
    if socket.is_some() && http.is_some() {
        return Err(
            "'--socket' and '--http' name two ways to the server: give at most one of them".to_string(),
        );
    }
    Ok((socket, http, rest))
}

/// The `--http` choice `tokens[i]` starts and how many tokens it takes, or None when it is not `--http`.
/// After a bare `--http`, the next token is its URL only when it starts with `http://` or `https://` (in any
/// ASCII case), so `rpc --http '<frame>'` and `call <tool> --http '<arguments>'` leave the frame or arguments
/// to the operation even when they contain `://`; an `https` URL taken here is refused by `checked_address`.
fn http_at(tokens: &[String], i: usize) -> Option<(Option<String>, usize)> {
    if let Some(url) = tokens[i].strip_prefix("--http=") {
        return Some((Some(url.to_string()), 1));
    }
    if tokens[i] != "--http" {
        return None;
    }
    let url = tokens.get(i + 1).filter(|next| is_http_url(next)).cloned();
    let used = 1 + usize::from(url.is_some());
    Some((url, used))
}

/// Whether `token` starts with `http://` or `https://`, in any ASCII case.
fn is_http_url(token: &str) -> bool {
    ["http://", "https://"].iter().any(|scheme| {
        token
            .get(..scheme.len())
            .is_some_and(|head| head.eq_ignore_ascii_case(scheme))
    })
}

/// The `--socket` value `tokens[i]` starts and how many tokens it takes, None when it is not `--socket`, or
/// the usage error for a `--socket` with no value.
fn socket_at(tokens: &[String], i: usize) -> Result<Option<(String, usize)>, String> {
    if let Some(path) = tokens[i].strip_prefix("--socket=") {
        return Ok(Some((path.to_string(), 1)));
    }
    if tokens[i] != "--socket" {
        return Ok(None);
    }
    let path = tokens.get(i + 1).ok_or("'--socket' needs a value")?;
    Ok(Some((path.clone(), 2)))
}

/// The checked `--socket` path and `--http` choice: a value naming anything but the Tessera server on this
/// machine is the usage error.
fn checked_address(
    socket: Option<String>,
    http: Option<Option<String>>,
) -> Result<(Option<PathBuf>, Option<BotHttp>), String> {
    let socket = match socket {
        None => None,
        Some(raw) => Some(local_socket_address(&raw).ok_or_else(|| {
            format!(
                "'--socket' must be the path of a local Unix socket (an absolute path, or unix:<absolute \
                 path>): botlink talks only to the Tessera server on this machine; got '{raw}'"
            )
        })?),
    };
    let http = match http {
        None => None,
        Some(None) => Some(BotHttp::Recorded),
        Some(Some(raw)) => Some(LocalHttpUrl::parse(&raw).map(BotHttp::Url).ok_or_else(|| {
            format!(
                "'--http' must be a URL of the Tessera server on this machine (http://127.0.0.1[:<port>][/<path>] \
                 or http://localhost[:<port>][/<path>]): botlink talks only to the Tessera server on this \
                 machine; got '{raw}'"
            )
        })?),
    };
    Ok((socket, http))
}
