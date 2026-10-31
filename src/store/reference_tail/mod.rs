//! The tails a failed unresolved reference is parked under (`unresolved_refs.name_tail`), as CodeGraph's
//! `src/db/reference-tail.ts` computes them, and the member tail the store keeps beside each reference
//! (`unresolved_refs.member_tail`) for the retry of a member reference parked under its module.

mod member_tail;
mod module_tail;
mod path_stem;
mod reference_name_tail;

pub use member_tail::member_tail;
pub use module_tail::module_tail;
pub use reference_name_tail::reference_name_tail;

#[cfg(test)]
mod member_tail_tests;
#[cfg(test)]
mod module_tail_tests;
#[cfg(test)]
mod path_stem_tests;
#[cfg(test)]
mod reference_name_tail_tests;
