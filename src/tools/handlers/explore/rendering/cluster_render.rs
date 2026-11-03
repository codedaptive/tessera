//! The source and proven back-references retained from one cluster.
use crate::tools::explore::{source::SourcePart,session::ExploreLineRange};
pub(crate) struct ClusterRender {pub parts:Vec<SourcePart>,pub covered:Vec<ExploreLineRange>,pub shrunk:bool}
