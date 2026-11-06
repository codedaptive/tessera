//! The source and proven back-references retained from one cluster.
use crate::explore::session::ExploreLineRange;
use crate::explore::source::SourcePart;
pub(crate) struct ClusterRender {
    pub parts: Vec<SourcePart>,
    pub covered: Vec<ExploreLineRange>,
    pub shrunk: bool,
}
