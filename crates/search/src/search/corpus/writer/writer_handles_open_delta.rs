//! `WriterHandles::open_delta`.

use std::path::Path;

use super::delta_handles::DeltaHandles;
use super::open_delta_handles::open_delta_handles;
use super::writer_handles::WriterHandles;

impl WriterHandles {
    /// The open delta tier of the sidecar at `sidecar`, opening (and so creating) it on the first call and keeping it
    /// for the next.
    pub(super) fn open_delta(&mut self, sidecar: &Path) -> Result<&DeltaHandles, String> {
        let delta = match self.delta.take() {
            Some(delta) => delta,
            None => open_delta_handles(sidecar)?,
        };
        Ok(self.delta.insert(delta))
    }
}
