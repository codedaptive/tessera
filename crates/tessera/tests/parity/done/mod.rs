//! The MISSION "Done" checks, one folder per check: xiu (Done 11) runs against a fixture repository; overlay (Done 6,
//! the overlay index) and vcs (Done 9, one VCS library) each judge evidence their `bin/` script gathered into
//! assertions, rendered PASS or FAIL one per line. completeness (Done 13), uncertainty (Done 14) and freshness
//! (Done 15) judge Tessera's raw answers against SPEC-codegraph-server rules 45 to 56 into rule verdicts. Those answers
//! are never normalised first, because output_text_strips.rs removes exactly the completeness lines, marks and state
//! lines these checks assert.
pub mod completeness;
pub mod freshness;
pub mod overlay;
pub mod uncertainty;
pub mod vcs;
pub(crate) mod xiu;

mod assertion;
mod render_assertions;
mod render_verdicts;
mod rule_verdict;

pub use assertion::Assertion;
pub use render_assertions::render_assertions;
pub use render_verdicts::render_verdicts;
pub use rule_verdict::RuleVerdict;
