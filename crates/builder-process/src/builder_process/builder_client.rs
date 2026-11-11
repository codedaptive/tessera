//! `BuilderClient`: the server's side of the index builder (the fork's `BuilderClient` in
//! `src/extensions/host/builder/client.ts`).

use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;

use super::client_shared::ClientShared;

/// The only thing the server uses to cause an index write. `start` runs the builder (`tessera builder`, which calls
/// `run_builder`) as a child and keeps it running: a builder that exits for any reason but `stop` is started again
/// after a backoff, and every root this client still holds, or was told is being built, is asked for again so the
/// new builder holds it as the old one did. A request while the builder is down waits for the next one (at most the
/// up wait) and then answers as if it had failed: `ensure` answers `none`, `caught_up` and `release` return, `sync`
/// and `clean_up_queue` fail, `fence` fails with "the index builder is not running", and `drain` and `unfence` return
/// at once without waiting. The builder exits once its stdin closes (this client stopped or this process gone), after its running job
/// gets the builder's exit grace.
pub struct BuilderClient {
    pub(super) shared: Arc<ClientShared>,
    /// The restart thread, joined by `stop`.
    pub(super) supervisor: Mutex<Option<JoinHandle<()>>>,
}
