//! The MCP protocol version the server claims.

/// The MCP protocol version `initialize` answers with, the one the fork claims. Tool annotations from later
/// versions are additive, so a definition may carry them under this version.
pub const PROTOCOL_VERSION: &str = "2024-11-05";
