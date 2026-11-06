//! Intended source split into new and provably held spans.
use crate::explore::session::ExploreLineRange;
#[derive(Debug, PartialEq, Eq)]
pub struct RangeDedup {
    pub emit: Vec<ExploreLineRange>,
    pub covered: Vec<ExploreLineRange>,
}
