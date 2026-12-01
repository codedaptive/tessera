//! What answers on the machine server's HTTP port.

/// The outcome of `probe_http_server`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HttpProbe {
    /// A Tessera server answered, naming its pid in `Codegraph-Server-Pid`.
    Serves { pid: u32 },
    /// Something accepted the connection but did not answer as a Tessera server.
    Other,
    /// Nothing accepted a connection.
    Nothing,
}
