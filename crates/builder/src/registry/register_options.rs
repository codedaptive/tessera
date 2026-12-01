//! What a registration changes (fork 4fdda779 project-registry.ts:252-263, the `opts` of `registerProject`).

use super::ProjectKind;

/// The default registers the root without seeding it and without metadata, which leaves an existing record's
/// bits, common dir and nonce, and the root's layer record, as they are. `base` and `kind` are checked against the
/// layer record (`ProjectLayer`, see `register_project`), never the record's fields: they are fixed at registration.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegisterOptions {
    /// Sets `PROJECT_FLAG_SEEDED`; false never clears it.
    pub seeded: bool,
    /// Replaces the recorded common dir when Some; None keeps it.
    pub common_dir: Option<String>,
    /// Replaces the recorded nonce when Some and non-empty; otherwise the recorded one stays.
    pub seed_nonce: Option<String>,
    /// The base the root is registered over; the caller passes the base's canonical root, stored as given. Given
    /// with a kind (`Index` or `Overlay`) at a root's first layer; later, Some must equal the recorded base, and None
    /// keeps it.
    pub base: Option<String>,
    /// Either kind with a base records a layer at a root's first layer; later, Some must equal the layer's kind, and
    /// None keeps whatever is recorded. A root with no layer has no kind.
    pub kind: Option<ProjectKind>,
}
