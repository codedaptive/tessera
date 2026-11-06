//! Shared adaptive role construction for sibling tests; production roles combine flow identities with graph family evidence.
use super::AdaptiveRoles;
pub(super) fn roles<'a>(
    spine: &[&'a str],
    named: &[&'a str],
    defines: bool,
    sibling: bool,
) -> AdaptiveRoles<'a> {
    AdaptiveRoles {
        spine: spine.iter().copied().collect(),
        named: named.iter().copied().collect(),
        defines,
        sibling,
    }
}
