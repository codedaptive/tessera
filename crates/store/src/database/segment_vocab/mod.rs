//! The segment vocabulary (`name_segment_vocab`, S-162): the gate on which node kinds give their name to it, the
//! rows one name writes, which writing a node of a segmentable kind fills; the `Store` methods sync and the prompt
//! hook will call to clear it, prune it, ask whether it is empty and heal an empty one; and its paged read in
//! `(segment, name)` order, which the tools will call (S-167).

mod clear_name_segment_vocab;
mod heal_segment_vocab_if_empty;
pub(in crate::database) mod insert_name_segments;
mod is_name_segment_vocab_empty;
mod name_segment_vocab_after;
pub(in crate::database) mod is_segmentable_kind;
mod prune_name_segment_vocab;
mod segmentable_kind_filter;
mod segmentable_names_after;
#[cfg(test)]
mod clear_name_segment_vocab_tests;
#[cfg(test)]
mod heal_segment_vocab_if_empty_tests;
#[cfg(test)]
mod insert_name_segments_tests;
#[cfg(test)]
mod is_name_segment_vocab_empty_tests;
#[cfg(test)]
mod name_segment_vocab_after_tests;
#[cfg(test)]
mod is_segmentable_kind_tests;
#[cfg(test)]
mod prune_name_segment_vocab_tests;
#[cfg(test)]
mod segmentable_kind_filter_tests;
#[cfg(test)]
mod segmentable_names_after_tests;
#[cfg(test)]
mod test_memory;
#[cfg(test)]
pub(in crate::database) mod test_vocab;
