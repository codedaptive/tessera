//! Scope and block node kinds for the languages supported by the pinned branch-guard walk.
pub(crate) struct BranchRules {
    pub boundaries: &'static [&'static str],
    pub inline: &'static [&'static str],
    pub bindings: &'static [&'static str],
    pub blocks: &'static [&'static str],
}
