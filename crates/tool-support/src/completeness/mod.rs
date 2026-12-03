//! Whether an answer is complete (SPEC-codegraph-server rules 45-47): the reasons an answer may be missing edges
//! (`ReasonKind`, `CompletenessReason`), their plain words (`reason_details`), the judgement an answer collects
//! (`Completeness`), its text line (`completeness_line`) and JSON object (`completeness_json`), and the two reads
//! the reasons share (`dispatch_reachable`, `failed_parse_count`), the judgement of an answer over a set of
//! nodes that the callers and impact answers share (`nodes_completeness`), and the callers answer's judgement,
//! public for the MCP tool and the CLI to share (`callers_completeness`).

pub mod callers_completeness;
pub mod completeness;
mod completeness_add;
mod completeness_is_complete;
pub mod completeness_json;
pub mod completeness_line;
pub mod completeness_reason;
pub mod dispatch_reachable;
pub mod failed_parse_count;
pub mod nodes_completeness;
pub mod reason_details;
pub mod reason_kind;
pub use callers_completeness::callers_completeness;
pub use completeness::Completeness;
pub use completeness_json::completeness_json;
pub use completeness_line::completeness_line;
pub use completeness_reason::CompletenessReason;
pub use dispatch_reachable::dispatch_reachable;
pub use failed_parse_count::failed_parse_count;
pub use nodes_completeness::nodes_completeness;
pub use reason_details::reason_details;
pub use reason_kind::ReasonKind;
#[cfg(test)]
mod completeness_add_tests;
#[cfg(test)]
mod completeness_is_complete_tests;
#[cfg(test)]
mod completeness_json_tests;
#[cfg(test)]
mod completeness_line_tests;
#[cfg(test)]
mod dispatch_reachable_tests;
#[cfg(test)]
mod failed_parse_count_tests;
#[cfg(test)]
mod reason_details_tests;
#[cfg(test)]
mod reason_kind_tests;
