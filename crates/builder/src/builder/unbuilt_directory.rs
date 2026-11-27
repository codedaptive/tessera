//! `UnbuiltDirectory`: the fork's `none.unbuilt` note for a directory with no usable build.

use serde::{Deserialize, Serialize};

/// A directory whose build failed or whose root was refused, except a plain root now inside git (a bare `none`).
/// The fork carries the refusal as free text, not a
/// closed set of reasons; failed builds have no `unsafe` field. This type does not decide whether to refuse a root.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UnbuiltDirectory {
    pub root: String,
    /// Why the root was refused (for example, `your home directory`); absent when its build failed.
    #[serde(rename = "unsafe", skip_serializing_if = "Option::is_none")]
    pub unsafe_reason: Option<String>,
}
