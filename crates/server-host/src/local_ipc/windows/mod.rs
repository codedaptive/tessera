//! The Windows local connection: named pipes with overlapped I/O, so a read can be bounded by a timeout or
//! woken by a shutdown from another thread, and a listener can wait for a client with a bound. Each pipe
//! handle is shared by every clone of its stream, as a socket's descriptor is.

mod connect_state;
mod create_pipe_instance;
#[cfg(test)]
mod create_pipe_instance_tests;
mod current_user_sid;
#[cfg(test)]
mod current_user_sid_tests;
#[cfg(test)]
mod dacl_sddl;
#[cfg(test)]
mod is_current_user;
mod local_listener;
mod local_listener_accept;
mod local_listener_bind;
mod local_listener_drop;
mod local_listener_readable_within;
mod local_listener_set_nonblocking;
mod local_stream;
mod local_stream_connect;
mod local_stream_read;
mod local_stream_ref_read;
mod local_stream_ref_write;
mod local_stream_set_nonblocking;
mod local_stream_set_read_timeout;
mod local_stream_shutdown;
mod local_stream_try_clone;
mod local_stream_write;
mod new_event;
mod os_error_is;
mod overlapped_io;
mod owner_only_descriptor;
mod owner_only_descriptor_attributes;
mod owner_only_descriptor_drop;
mod owner_only_descriptor_new;
#[cfg(test)]
mod owner_only_descriptor_tests;
mod owner_only_sddl;
#[cfg(test)]
mod owner_only_sddl_tests;
mod pending_connect;
mod pending_connect_cancel;
mod pending_connect_connected_within;
mod pipe_shared;
mod wide_name;
use connect_state::ConnectState;
use create_pipe_instance::create_pipe_instance;
use current_user_sid::current_user_sid;
#[cfg(test)]
use dacl_sddl::dacl_sddl;
#[cfg(test)]
use is_current_user::is_current_user;
pub use local_listener::LocalListener;
pub use local_stream::LocalStream;
use new_event::new_event;
use os_error_is::os_error_is;
use overlapped_io::overlapped_io;
use owner_only_descriptor::OwnerOnlyDescriptor;
use owner_only_sddl::owner_only_sddl;
use pending_connect::PendingConnect;
pub(super) use pipe_shared::PipeShared;
use wide_name::wide_name;
