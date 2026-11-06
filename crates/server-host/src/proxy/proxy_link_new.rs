//! `ProxyLink::new`.

use super::{LinkState, LinkStatus, ProxyLink};
use crate::server::protocol::Session;
use std::io::Write;
use std::sync::mpsc::channel;
use std::sync::{Arc, Condvar, Mutex, Weak};

impl ProxyLink {
    /// A proxy still connecting, writing to `out` and serving in-process with `fallback` when it must. Its
    /// offline worker starts here: it serves each queued line in order and ends once the queue's sender is
    /// dropped (`close`, or the proxy itself going away).
    pub fn new(fallback: Session, out: Box<dyn Write + Send>) -> Arc<ProxyLink> {
        Arc::new_cyclic(|weak: &Weak<ProxyLink>| {
            let (offline, queued) = channel::<String>();
            let link = weak.clone();
            let worker = std::thread::spawn(move || {
                for line in queued {
                    match link.upgrade() {
                        Some(link) => link.serve_offline(&line),
                        None => return,
                    }
                }
            });
            ProxyLink {
                state: Mutex::new(LinkState {
                    status: LinkStatus::Connecting,
                    pending: Vec::new(),
                    init_id: None,
                    inflight: Vec::new(),
                    init_line: None,
                    offline,
                    closed: false,
                }),
                changed: Condvar::new(),
                out: Mutex::new(out),
                fallback,
                offline_worker: Mutex::new(Some(worker)),
            }
        })
    }
}
