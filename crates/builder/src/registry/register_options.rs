//! What a registration changes (fork 4fdda779 project-registry.ts:252-263, the `opts` of `registerProject`).

/// The default registers the root without seeding it and without metadata, which leaves an existing record's
/// bits, common dir and nonce as they are.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RegisterOptions {
    /// Sets `PROJECT_FLAG_SEEDED`; false never clears it.
    pub seeded: bool,
    /// Replaces the recorded common dir when Some; None keeps it.
    pub common_dir: Option<String>,
    /// Replaces the recorded nonce when Some and non-empty; otherwise the recorded one stays.
    pub seed_nonce: Option<String>,
}
