//! The parity harness's Rust half (docs/MISSION "Done" 1 and 2; tests/parity/README.md).
//!
//! The shell half (`bin/run-harness.sh`, `tool/`, `scenarios/`) runs a tool and keeps its raw answers outside the
//! repo; this half turns raw answers into goldens with the one normaliser and compares two answer sets. The harness
//! reaches it through two ignored tests, `harness_normalise` and `harness_compare`, which read their inputs from the
//! environment. Everything else here is plain unit tests that need neither a tool nor the network.

mod answer_key;
mod answer_key_display;
mod answer_key_new;
mod answer_set;
mod compare_answer_sets;
mod difference;
mod difference_display;
mod difference_key;
mod load_answer_set;
mod normalise_answer_dir;
mod normalise_text;
mod read_substitutions;
mod run_compare;
mod run_normalise;
#[cfg(test)]
mod test_dir;
#[cfg(test)]
mod test_dir_drop;
#[cfg(test)]
mod test_dir_new;
#[cfg(test)]
mod test_dir_read;
#[cfg(test)]
mod test_dir_write;

#[cfg(test)]
mod answer_key_display_tests;
#[cfg(test)]
mod answer_key_new_tests;
#[cfg(test)]
mod answer_key_tests;
#[cfg(test)]
mod compare_answer_sets_tests;
#[cfg(test)]
mod difference_display_tests;
#[cfg(test)]
mod difference_key_tests;
#[cfg(test)]
mod load_answer_set_tests;
#[cfg(test)]
mod normalise_answer_dir_tests;
#[cfg(test)]
mod normalise_text_tests;
#[cfg(test)]
mod read_substitutions_tests;
