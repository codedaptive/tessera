//! Which `serve --mcp` this process is.

/// How `serve --mcp` runs, decided from the environment (`ServeEnv::from_process`), as the fork's
/// `MCPServer.start` decides: the detached machine server itself, the proxy a host launches (the usual case),
/// or a direct stdio session that uses no server (`CODEGRAPH_NO_DAEMON`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ServeMode {
    /// One session on stdio, served by this process alone.
    #[default]
    Direct,
    /// Find or start the machine server and proxy the session to it.
    Proxy,
    /// Be the machine server (`CODEGRAPH_DAEMON_INTERNAL`, set on the process the proxy starts).
    Server,
}
