//! Control types shared by the declaration dispatcher, member handlers and the capture scanner.

mod cpp_brace_state;
mod cpp_brace_state_scan;
mod create_node_with_target;
mod dispatch_outcome;
mod extracted_node_index;
mod hook_capture_frame;
mod import_hook_outcome;
mod compose_receiver_qualified_name;
mod build_qualified_name;
mod member_form;
mod walked_syntax_ids;

pub(crate) use cpp_brace_state::CppBraceState;
pub(crate) use dispatch_outcome::DispatchOutcome;
pub(crate) use extracted_node_index::ExtractedNodeIndex;
pub(crate) use hook_capture_frame::HookCaptureFrame;
pub(crate) use import_hook_outcome::ImportHookOutcome;
pub(crate) use member_form::MemberForm;
pub(crate) use walked_syntax_ids::WalkedSyntaxIds;

#[cfg(test)]
mod build_qualified_name_tests;
#[cfg(test)]
mod compose_receiver_qualified_name_tests;
#[cfg(test)]
mod cpp_brace_state_scan_tests;
#[cfg(test)]
mod create_node_with_target_tests;
