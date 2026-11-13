//! `codegraph_suspects` arguments: the target limit, the edges per target and the output format.

mod default_max_edges;
mod mcp_default_limit;
mod parse_edges;
mod parse_limit;
mod parse_refused;
mod parse_suspects_args;
mod safe_integer;
mod suspects_args;
mod suspects_format;

pub use default_max_edges::DEFAULT_MAX_EDGES;
pub use mcp_default_limit::MCP_DEFAULT_LIMIT;
pub use parse_edges::parse_edges;
pub use parse_limit::parse_limit;
pub use parse_refused::ParseRefused;
pub use parse_suspects_args::parse_suspects_args;
pub use suspects_args::SuspectsArgs;
pub use suspects_format::SuspectsFormat;

#[cfg(test)]
mod mcp_default_limit_tests;
#[cfg(test)]
mod default_max_edges_tests;
#[cfg(test)]
mod parse_limit_tests;
#[cfg(test)]
mod parse_edges_tests;
#[cfg(test)]
mod parse_suspects_args_tests;
#[cfg(test)]
mod safe_integer_tests;
