//! Immutable, call-local source inputs. Prior state is typed and trusted, never read from wire args.
use super::super::{flow::ExploreFlow, gather::ExploreGather};
use crate::tools::{
    explore::{diagnostics::ExploreOutputBudget, session::ExploreProjectState},
    project::IndexedProject,
};
pub(crate) struct RenderContext<'a> {
    pub project: &'a IndexedProject,
    pub gather: &'a ExploreGather,
    pub flow: &'a ExploreFlow,
    pub budget: ExploreOutputBudget,
    pub max_files: usize,
    pub prior: Option<&'a ExploreProjectState>,
    pub numbered: bool,
    pub dedup: bool,
    pub adaptive: bool,
}
