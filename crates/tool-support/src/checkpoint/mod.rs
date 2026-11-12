//! Answer checkpoints: which state of the workspace an answer reflects, and the footer that reports it
//! (fork 4fdda779 src/extensions/host/fresh/checkpoint.ts).

mod answer_checkpoint;
mod append_checkpoint_footer;
mod dirty;
mod format_checkpoint_text;
mod measure_pending;
mod measure_pending_with;
mod read_checkpoint;
mod with_answer_checkpoint_properties;
pub use answer_checkpoint::AnswerCheckpoint;
pub use append_checkpoint_footer::append_checkpoint_footer;
pub use dirty::Dirty;
pub use format_checkpoint_text::format_checkpoint_text;
pub use measure_pending::measure_pending;
pub use read_checkpoint::read_checkpoint;
pub use with_answer_checkpoint_properties::with_answer_checkpoint_properties;
#[cfg(test)]
mod answer_checkpoint_tests;
#[cfg(test)]
mod append_checkpoint_footer_tests;
#[cfg(test)]
mod dirty_tests;
#[cfg(test)]
mod format_checkpoint_text_tests;
#[cfg(test)]
mod measure_pending_with_tests;
#[cfg(test)]
mod read_checkpoint_tests;
#[cfg(test)]
mod with_answer_checkpoint_properties_tests;
