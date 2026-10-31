//! The machine server (spec item 1): one server per user state dir, detached from every client, serving each
//! connection over a Unix socket with a session of its own and one shared engine. Its lock, socket and log
//! live in the state dir; a connection starts with the server hello and the optional client hello.

mod accept_connections;
mod accepting;
mod acquire_server_lock;
mod bind_first_usable_socket;
mod client_hello;
mod client_peers;
mod daemon;
mod daemon_client_count;
mod daemon_start;
mod daemon_start_error;
mod daemon_start_error_display;
mod daemon_stop;
mod ensure_state_dir;
mod is_process_alive;
mod lock_acquire;
mod max_hello_line_bytes;
mod parse_client_hello_line;
mod read_client_hello;
mod refresh_server_lock;
mod remove_own_server_lock;
mod serve_connection;
mod server_hello;
mod server_lock;
mod server_lock_decode;
mod server_lock_encode;
mod server_paths;
mod server_paths_for_state_dir;
mod session_for_peers;
mod state_dir;
mod state_dir_identity;
mod wait_for_stop_signal;
mod write_exclusive_temp;

pub use accept_connections::accept_connections;
pub use accepting::Accepting;
pub use acquire_server_lock::acquire_server_lock;
pub use bind_first_usable_socket::bind_first_usable_socket;
pub use client_hello::ClientHello;
pub use client_peers::ClientPeers;
pub use daemon::Daemon;
pub use daemon_start_error::DaemonStartError;
pub use ensure_state_dir::ensure_state_dir;
pub use is_process_alive::is_process_alive;
pub use lock_acquire::LockAcquire;
pub use max_hello_line_bytes::MAX_HELLO_LINE_BYTES;
pub use parse_client_hello_line::parse_client_hello_line;
pub use read_client_hello::read_client_hello;
pub use refresh_server_lock::refresh_server_lock;
pub use remove_own_server_lock::remove_own_server_lock;
pub use serve_connection::serve_connection;
pub use server_hello::ServerHello;
pub use server_lock::ServerLock;
pub use server_paths::ServerPaths;
pub use session_for_peers::session_for_peers;
pub use state_dir::state_dir;
pub use state_dir_identity::state_dir_identity;
pub use wait_for_stop_signal::wait_for_stop_signal;
pub use write_exclusive_temp::write_exclusive_temp;

#[cfg(test)]
mod accept_connections_tests;
#[cfg(test)]
mod accepting_tests;
#[cfg(test)]
mod acquire_server_lock_tests;
#[cfg(test)]
mod bind_first_usable_socket_tests;
#[cfg(test)]
mod client_hello_tests;
#[cfg(test)]
mod client_peers_tests;
#[cfg(test)]
mod daemon_client_count_tests;
#[cfg(test)]
mod daemon_start_error_display_tests;
#[cfg(test)]
mod daemon_start_error_tests;
#[cfg(test)]
mod daemon_start_tests;
#[cfg(test)]
mod daemon_stop_tests;
#[cfg(test)]
mod daemon_tests;
#[cfg(test)]
mod ensure_state_dir_tests;
#[cfg(test)]
mod is_process_alive_tests;
#[cfg(test)]
mod lock_acquire_tests;
#[cfg(test)]
mod max_hello_line_bytes_tests;
#[cfg(test)]
mod parse_client_hello_line_tests;
#[cfg(test)]
mod read_client_hello_tests;
#[cfg(test)]
mod refresh_server_lock_tests;
#[cfg(test)]
mod remove_own_server_lock_tests;
#[cfg(test)]
mod serve_connection_tests;
#[cfg(test)]
mod server_hello_tests;
#[cfg(test)]
mod server_lock_decode_tests;
#[cfg(test)]
mod server_lock_encode_tests;
#[cfg(test)]
mod server_lock_tests;
#[cfg(test)]
mod server_paths_for_state_dir_tests;
#[cfg(test)]
mod server_paths_tests;
#[cfg(test)]
mod session_for_peers_tests;
#[cfg(test)]
mod state_dir_identity_tests;
#[cfg(test)]
mod state_dir_tests;
#[cfg(test)]
mod wait_for_stop_signal_tests;
#[cfg(test)]
mod write_exclusive_temp_tests;
