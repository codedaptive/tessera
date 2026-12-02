//! The HTTP transport's tests that open real loopback sockets or write real files, against the crate's public
//! surface.

mod support;

mod http_exchange;
mod probe_http_server;
mod record_http_port;
mod serve_http_connection;
mod start_http_listener;
