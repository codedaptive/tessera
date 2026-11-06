//! Adaptive admission, body funding and source-order skeleton emission use call-local planning state, not shared history.

use super::super::rank::ExploreFileGroup;
use super::body_focus_lines;
use super::AdaptiveSource;
use super::FileBudget;
use super::RenderContext;
use super::ALLOCATION_POLICY;
mod adaptive_roles;
use adaptive_roles::AdaptiveRoles;
mod adaptive_body;
use adaptive_body::AdaptiveBody;
mod adaptive_bodies;
use adaptive_bodies::AdaptiveBodies;
mod collect_adaptive_roles;
use collect_adaptive_roles::collect_adaptive_roles;
mod is_adaptive_callable;
use is_adaptive_callable::is_adaptive_callable;
mod is_oversize_spine_file;
use is_oversize_spine_file::is_oversize_spine_file;
mod adaptive_eligible;
pub(super) use adaptive_eligible::adaptive_eligible;
mod adaptive_body_priority;
use adaptive_body_priority::adaptive_body_priority;
mod rank_adaptive_bodies;
pub(super) use rank_adaptive_bodies::rank_adaptive_bodies;
mod select_adaptive_bodies;
pub(super) use select_adaptive_bodies::select_adaptive_bodies;
mod adaptive_signature_line;
use adaptive_signature_line::adaptive_signature_line;
mod adaptive_signature;
use adaptive_signature::adaptive_signature;
mod emit_adaptive_source;
pub(super) use emit_adaptive_source::emit_adaptive_source;
#[cfg(test)]
mod adaptive_body_priority_tests;
#[cfg(test)]
mod adaptive_eligible_tests;
#[cfg(test)]
mod adaptive_fixture_tests;
#[cfg(test)]
mod adaptive_signature_line_tests;
#[cfg(test)]
mod adaptive_signature_tests;
#[cfg(test)]
mod collect_adaptive_roles_tests;
#[cfg(test)]
mod emit_adaptive_source_tests;
#[cfg(test)]
mod is_adaptive_callable_tests;
#[cfg(test)]
mod is_oversize_spine_file_tests;
#[cfg(test)]
mod rank_adaptive_bodies_tests;
#[cfg(test)]
mod select_adaptive_bodies_tests;
