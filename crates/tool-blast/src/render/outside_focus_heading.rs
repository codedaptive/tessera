//! `outside_focus_heading`: the heading over the dependents outside the session focus.

/// The fork's `outsideFocusHeading` (shared/focus.ts:23-29): `## Outside focus (N)`, the heading line the
/// callers and impact tools print over the part of their answer outside the focus.
pub(crate) fn outside_focus_heading(count: usize) -> String {
    format!("## Outside focus ({count})")
}
