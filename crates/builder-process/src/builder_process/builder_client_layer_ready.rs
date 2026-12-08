//! `BuilderClient::layer_ready`: a reader's ask that a layer root be current before it answers from it, in the
//! default folder.

use std::path::Path;

use super::{BuilderClient, LayerReadiness};

impl BuilderClient {
    /// `layer_ready_in` in the default index folder.
    pub fn layer_ready(&self, state_dir: &Path, root: &Path) -> LayerReadiness {
        self.layer_ready_in(state_dir, root, None)
    }
}
