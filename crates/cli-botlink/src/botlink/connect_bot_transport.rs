//! Reaching the one Tessera server on this machine for a botLink operation.

use super::{other_version_refusal, socket_exchange, BotTransport};
use ::cli_support::ServeEnv;
use ::server_host::control::may_start_server;
use ::server_host::daemon::state_dir;
use ::server_host::daemon::ClientHello;
use ::server_host::proxy::connect_with_hello;
use ::server_host::proxy::find_or_start_server;
use ::server_host::proxy::spawn_detached_server;
use ::server_host::proxy::ServerConnect;
use ::server_host::proxy::SERVER_HELLO_TIMEOUT;
use ::shared::PROGRAM_NAME;
use std::path::Path;

/// A transport on a session of the machine server, or the failure to report (exit 1). The server is the one
/// at `socket` when given (never started), otherwise the one of the state dir `env` names, found or started
/// exactly as `serve --mcp` finds or starts it (`find_or_start_server`, replacing a server of an older release
/// first, `may_start_server`). Either way it must run this release; at a given `socket`, a server of another
/// version is refused with `other_version_refusal`, the message `connect_http_transport` refuses one with. The
/// client hello makes the session any MCP client's: `launch_dir` fixes its repo anchor (so `projectPath` must lie
/// inside it, as for every session), it has no focus, and its tool allowlist is this process's
/// `CODEGRAPH_MCP_TOOLS`, applied by the
/// server to the listing and the calls. Over the socket botLink sends no `initialize`: the server's sessions need
/// none, and each operation is one connection.
pub fn connect_bot_transport(
    socket: Option<&Path>,
    env: &ServeEnv,
    launch_dir: &Path,
) -> Result<BotTransport, String> {
    let version = env!("CARGO_PKG_VERSION");
    let hello = ClientHello {
        codegraph_client: 1,
        pid: std::process::id(),
        host_pid: None,
        launch_dir: Some(launch_dir.to_string_lossy().into_owned()),
        focus: Vec::new(),
        tools: env.tools.clone().unwrap_or_default(),
    };
    let mut stream = match socket {
        Some(socket) => match connect_with_hello(socket, version, SERVER_HELLO_TIMEOUT, &hello) {
            ServerConnect::Connected(stream) => stream,
            ServerConnect::OlderVersion(other) | ServerConnect::OtherVersion(other) => {
                return Err(other_version_refusal(&socket.display().to_string(), &other, version))
            }
            ServerConnect::Unreachable => {
                return Err(format!(
                    "no Tessera server answered on {}",
                    socket.display()
                ))
            }
        },
        None => {
            let state = state_dir(env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref())?;
            let replace = |answered: bool| may_start_server(&state, version, answered);
            find_or_start_server(&state, version, &hello, &replace, &spawn_detached_server)
                .ok_or_else(|| {
                    format!(
                        "no Tessera server of version {version} answered for {} and none could be started \
                         (a server of another version may hold it; see `{PROGRAM_NAME} daemon`)",
                        state.display()
                    )
                })?
        }
    };
    let endpoint = stream
        .peer_addr()
        .ok()
        .and_then(|addr| addr.as_pathname().map(|p| p.display().to_string()));
    Ok(BotTransport {
        kind: "socket".to_string(),
        endpoint,
        build: Some(version.to_string()),
        send: Box::new(move |frame, last| socket_exchange(&mut stream, frame, last)),
    })
}
