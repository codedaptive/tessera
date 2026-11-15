//! How far a navigation call, or a local's initializer, is read (fork frameworks/expo-router.ts:166-167).

/// Lines a single navigation call is allowed to span.
pub(super) const MAX_CALL_LINES: usize = 12;
