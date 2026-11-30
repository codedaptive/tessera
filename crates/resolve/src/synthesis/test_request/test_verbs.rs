//! `TEST_VERBS`: the request verbs a test's call is named for (fork 4fdda779, tier-synthesizer.ts:921).

/// The lower-case verbs as a regex alternation, spliced into the request patterns (4fdda779 tier-synthesizer.ts:921).
pub(super) const TEST_VERBS: &str = "get|post|put|patch|delete|head|options";
