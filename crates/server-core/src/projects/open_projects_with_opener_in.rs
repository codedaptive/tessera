//! `OpenProjects::with_opener_in`.

use super::{OpenProjects, ProjectOpenerIn};

impl OpenProjects {
    /// This table, opening with `opener` a project a request names in a data folder other than the server's own
    /// (`open_in`); without one such an open is refused.
    pub fn with_opener_in(self, opener: ProjectOpenerIn) -> OpenProjects {
        OpenProjects {
            opener_in: Some(opener),
            ..self
        }
    }
}
