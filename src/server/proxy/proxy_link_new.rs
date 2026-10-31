//! `ProxyLink::new`.

use super::{LinkState, LinkStatus, ProxyLink};
use crate::server::protocol::Session;
use std::io::Write;
use std::sync::{Arc, Mutex};

impl ProxyLink {
    /// A proxy still connecting, writing to `out` and serving in-process with `fallback` when it must.
    pub fn new(fallback: Session, out: Box<dyn Write + Send>) -> Arc<ProxyLink> {
        Arc::new(ProxyLink {
            state: Mutex::new(LinkState {
                status: LinkStatus::Connecting,
                pending: Vec::new(),
                init_id: None,
                inflight: Vec::new(),
            }),
            out: Mutex::new(out),
            fallback,
        })
    }
}
