//! The JSON-RPC 2.0 error codes the server answers with.

/// Standard JSON-RPC 2.0 error codes; `as i64` gives the wire value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    /// The line is not JSON.
    ParseError = -32700,
    /// The JSON is not a JSON-RPC 2.0 message.
    InvalidRequest = -32600,
    /// The method is not one the server answers.
    MethodNotFound = -32601,
    /// A `tools/call` names no tool, or one the registry does not resolve (`ToolRegistry::resolve`).
    InvalidParams = -32602,
    /// A tool failed in a way it could not express as an answer.
    InternalError = -32603,
}
