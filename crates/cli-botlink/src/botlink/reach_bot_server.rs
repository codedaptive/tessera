//! Reaching, or starting, the machine server of botlink's state dir.

use ::cli_support::ServeEnv;
use ::server_host::control::may_start_server;
use ::server_host::daemon::state_dir;
use ::server_host::daemon::ClientHello;
use ::server_host::local_ipc::LocalStream;
use ::server_host::proxy::reach_server;
use ::server_host::proxy::spawn_detached_server;

/// A connection, with `hello` sent, to the server of this release for the state dir `env` names, found or
/// started as every CLI command finds or starts it (`reach_server`; an older server is stopped first,
/// `may_start_server`). botlink prints none of the replace step's lines (server spec rule 23). Err is the
/// sentence botlink reports in its JSON: the state dir's own error, or why the server could not be reached or
/// started (`ReachFailure`'s text).
pub fn reach_bot_server(env: &ServeEnv, hello: &ClientHello) -> Result<LocalStream, String> {
    let version = env!("CARGO_PKG_VERSION");
    let state = state_dir(env.state_dir.as_deref(), env.xdg_state_home.as_deref(), env.home.as_deref())?;
    let line = serde_json::to_string(hello).map_err(|e| e.to_string())?;
    let replace = |answered: bool| may_start_server(&state, version, answered, &|_: &str| {});
    reach_server(&state, version, &line, &replace, &spawn_detached_server)
        .map_err(|failure| failure.to_string())
}
