//! `boundary_before`: is the keyword at a position a whole word, not a member or part of a longer name?

use super::is_id_continue::is_id_continue;

/// False when the character before `i` is `$`, `.` or an identifier character: `foo.import`, `$import`, `reimport`
/// are no statement. The fork's `(?<![$.\p{ID_Continue}])`.
pub(super) fn boundary_before(s: &str, i: usize) -> bool {
    s[..i]
        .chars()
        .next_back()
        .is_none_or(|c| c != '.' && !is_id_continue(c))
}
