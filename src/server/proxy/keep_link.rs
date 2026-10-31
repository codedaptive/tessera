//! Keeping the proxy attached to a server.

use super::{DaemonRetry, ProxyLink};
use std::os::unix::net::UnixStream;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Attaches `link` to the server `connect` finds, and keeps doing so for the life of the client, as the
/// fork's proxy retry: while no server can be reached, or after the attached one went away (an upgrade,
/// `tessera daemon --stop`, a crash), the session is served in-process, and `connect` is tried again after
/// `retry.base`, doubling up to `retry.max`. A server found mid-session is sent the client's `initialize`
/// first. A link that stayed attached for at least `retry.max` starts the backoff over; one that keeps dropping
/// right after it attaches keeps backing off. Without `retry` it tries once. `sleep` waits (`thread::sleep` in
/// the proxy). Returns when the client has gone, or when retrying is off and the one try is over.
pub fn keep_link(
    link: &Arc<ProxyLink>,
    connect: &dyn Fn() -> Option<UnixStream>,
    retry: Option<DaemonRetry>,
    sleep: &dyn Fn(Duration),
) {
    let mut found_before = false;
    let mut delay = retry.map(|r| r.base);
    while !link.is_closed() {
        match connect() {
            Some(stream) => {
                if found_before {
                    eprintln!(
                        "[CodeGraph MCP] Shared daemon reachable; proxying this session to it instead of serving \
                         in-process."
                    );
                }
                let attached = Instant::now();
                link.attach(stream, found_before);
                link.wait_while_attached();
                if retry.is_some_and(|r| attached.elapsed() >= r.max) {
                    delay = retry.map(|r| r.base);
                }
            }
            None => {
                link.fail("Shared daemon unavailable; serving this session in-process (degraded).")
            }
        }
        found_before = true;
        let (Some(retry), Some(wait), false) = (retry, delay, link.is_closed()) else {
            return;
        };
        sleep(wait);
        delay = Some((wait * 2).min(retry.max));
    }
}
