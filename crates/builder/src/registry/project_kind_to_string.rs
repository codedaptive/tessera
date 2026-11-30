//! A `ProjectKind` spelled as the store's layer kind.

use super::ProjectKind;
use ::store::schema::{LAYER_KIND_INDEX, LAYER_KIND_OVERLAY};

impl From<ProjectKind> for String {
    fn from(kind: ProjectKind) -> Self {
        match kind {
            ProjectKind::Index => LAYER_KIND_INDEX,
            ProjectKind::Overlay => LAYER_KIND_OVERLAY,
        }
        .to_owned()
    }
}
