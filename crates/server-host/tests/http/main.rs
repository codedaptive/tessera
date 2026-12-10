//! The HTTP transport's tests that open real loopback sockets or write real files, against the crate's public
//! surface.

// The unit tests' `test_shared` file, shared rather than copied; it reaches the crate through these names.
use ::server_host::{engine, http};
#[path = "../../src/http/test_shared.rs"]
mod support;

mod http_exchange;
mod pick_free_port;
mod probe_http_server;
mod record_http_port;
mod serve_http_connection;
mod start_http_listener;
