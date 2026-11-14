//! `blank_duplicate_begins`: pascal-preparse.ts:659-682.

use super::conditional_group::ConditionalGroup;
use super::open_blocks::{open_blocks, Opener};

/// For every conditional (holding no conditional of its own) whose branches each leave blocks open for the code after
/// it to close, push ranges onto `ranges`. When the branches all leave the same number of `begin`s open, the `begin`s
/// each branch after the first leaves open are ranged: read together, they would open that many blocks more than the
/// code closes, and a branch's statements can sit in the first branch's block, as the graph doesn't read nesting. When
/// each opens one body, some with `asm` and some with `begin` (an assembler and a Pascal version of a routine sharing
/// one `end`), each assembler branch is ranged whole, so the Pascal one is the body; the graph reads nothing in
/// assembler.
pub(crate) fn blank_duplicate_begins(s: &[u16], groups: &[ConditionalGroup], ranges: &mut Vec<(usize, usize)>) {
    for ConditionalGroup { bounds, nested } in groups {
        if nested.len() < 2 || nested.contains(&true) {
            continue;
        }
        let Some(open) = branches_open(s, bounds, nested.len()) else { continue };
        let kinds = |kind: Opener| open.iter().filter(|o| o.iter().all(|&(_, k)| k == kind)).count();
        let (begins, asms) = (kinds(Opener::Begin), kinds(Opener::Asm));
        if begins == open.len() && open.iter().all(|o| o.len() == open[0].len()) {
            ranges.extend(open[1..].iter().flatten().map(|&(at, _)| (at, at + 5)));
        } else if open.iter().all(|o| o.len() == 1) && asms > 0 && begins > 0 && begins + asms == open.len() {
            let mut kept = false;
            for (b, o) in open.iter().enumerate() {
                let (at, kind) = o[0];
                if kind == Opener::Asm {
                    ranges.push((bounds[2 * b + 1], bounds[2 * b + 2]));
                } else if kept {
                    ranges.push((at, at + 5));
                } else {
                    kept = true;
                }
            }
        }
    }
}

/// The blocks each of a group's `branches` leaves open, or `None` when one leaves none open or closes one it didn't
/// open.
fn branches_open(s: &[u16], bounds: &[usize], branches: usize) -> Option<Vec<Vec<(usize, Opener)>>> {
    (0..branches)
        .map(|b| open_blocks(s, bounds[2 * b + 1], bounds[2 * b + 2]).filter(|blocks| !blocks.is_empty()))
        .collect()
}
