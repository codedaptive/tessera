#![cfg(unix)]

use super::test_out::{fallback, SharedOut};
use super::ProxyLink;
use std::net::Shutdown;
use std::os::unix::net::UnixStream;
use std::time::Duration;

#[test]
fn returns_once_the_server_connection_ends() {
    let link = ProxyLink::new(fallback(), Box::new(SharedOut::default()));
    // Not attached: nothing to wait for.
    link.wait_while_attached();
    let (ours, theirs) = UnixStream::pair().unwrap();
    link.attach(ours, false);
    let closer = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(50));
        theirs.shutdown(Shutdown::Both).unwrap();
    });
    link.wait_while_attached();
    closer.join().unwrap();
}
