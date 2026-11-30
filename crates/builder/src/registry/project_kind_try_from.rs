//! A `ProjectKind` read from the store's layer kind spelling.

use super::ProjectKind;
use ::store::schema::{LAYER_KIND_INDEX, LAYER_KIND_OVERLAY};

/// `LAYER_KIND_INDEX` and `LAYER_KIND_OVERLAY` map to their kinds; any other value is an error naming it.
impl TryFrom<String> for ProjectKind {
    type Error = String;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        match value.as_str() {
            LAYER_KIND_INDEX => Ok(ProjectKind::Index),
            LAYER_KIND_OVERLAY => Ok(ProjectKind::Overlay),
            _ => Err(format!("unknown project kind {value:?}")),
        }
    }
}
