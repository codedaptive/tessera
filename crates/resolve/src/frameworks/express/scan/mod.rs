//! Text scanners the Express route extractor reads calls with (fork express.ts).

mod closes_on_line;
mod function_body_end;
mod match_delim;
mod regex_literal_end_at;
mod scan_call;
mod scanned_call;
mod top_level_args;

pub(super) use function_body_end::function_body_end;
pub(super) use match_delim::match_delim;
pub(super) use scan_call::scan_call;
pub(super) use top_level_args::top_level_args;

#[cfg(test)]
mod match_delim_tests;
#[cfg(test)]
mod closes_on_line_tests;
#[cfg(test)]
mod regex_literal_end_at_tests;
#[cfg(test)]
mod scan_call_tests;
#[cfg(test)]
mod top_level_args_tests;
#[cfg(test)]
mod function_body_end_tests;
