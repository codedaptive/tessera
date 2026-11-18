//! `ServeEnv::from_process`.

use super::{ServeEnv, ServeMode};
use ::server_core::allowlist::MCP_TOOLS_ENV;
use ::server_core::projects::PROJECT_IDLE_ENV;
use ::server_core::serve_env::DAEMON_INTERNAL_ENV;
use ::server_core::serve_env::HOST_PPID_ENV;

impl ServeEnv {
    /// The environment `env` describes (one variable's value by name; `std::env::var(..).ok()` in the binary)
    /// for a process whose parent was `parent_pid` at startup. The mode, as the fork decides it: a truthy
    /// `CODEGRAPH_DAEMON_INTERNAL` makes this process the server (checked first, so the server never starts
    /// another); a truthy `CODEGRAPH_NO_DAEMON` a direct session; otherwise the proxy. Truthy is set, non-empty,
    /// and neither `0` nor `false` (any case). The builder program is not the environment's: it is left None.
    pub fn from_process(env: &dyn Fn(&str) -> Option<String>, parent_pid: u32) -> ServeEnv {
        let truthy = |name: &str| {
            env(name).is_some_and(|v| !v.is_empty() && v != "0" && !v.eq_ignore_ascii_case("false"))
        };
        let mode = if truthy(DAEMON_INTERNAL_ENV) {
            ServeMode::Server
        } else if truthy("CODEGRAPH_NO_DAEMON") {
            ServeMode::Direct
        } else {
            ServeMode::Proxy
        };
        ServeEnv {
            mode,
            tools: env(MCP_TOOLS_ENV),
            project_idle: env(PROJECT_IDLE_ENV),
            state_dir: env("CODEGRAPH_STATE_DIR"),
            xdg_state_home: env("XDG_STATE_HOME"),
            home: env("HOME").filter(|h| !h.is_empty()).map(Into::into),
            host_ppid: env(HOST_PPID_ENV),
            ppid_poll: env("CODEGRAPH_PPID_POLL_MS"),
            client_sweep: env("CODEGRAPH_DAEMON_CLIENT_SWEEP_MS"),
            install_check: env("CODEGRAPH_DAEMON_INSTALL_CHECK_MS"),
            startup_handshake: env("CODEGRAPH_STARTUP_HANDSHAKE_TIMEOUT_MS"),
            no_watchdog: env("CODEGRAPH_NO_WATCHDOG"),
            watchdog_timeout: env("CODEGRAPH_WATCHDOG_TIMEOUT_MS"),
            daemon_retry: env("CODEGRAPH_DAEMON_RETRY_MS"),
            daemon_retry_max: env("CODEGRAPH_DAEMON_RETRY_MAX_MS"),
            parent_pid,
            builder_program: None,
        }
    }
}
