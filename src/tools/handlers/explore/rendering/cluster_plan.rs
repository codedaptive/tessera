//! A source snapshot's ranges, clusters and exact-body focus sites, all call-local.
use super::{ExploreCluster, ExploreRange};
use crate::tools::explore::{session::ExploreLineRange, source::SourceView};
pub(crate) struct ClusterPlan<'a> {
    pub path: String,
    pub view: SourceView<'a>,
    pub raw_view: SourceView<'a>,
    pub ranges: Vec<ExploreRange>,
    pub clusters: Vec<ExploreCluster>,
    pub oversize: Vec<ExploreRange>,
    pub gap: u32,
    pub served: Vec<ExploreLineRange>,
    pub pinned: bool,
    pub exact_focus: Vec<(ExploreLineRange, Vec<u32>)>,
}
