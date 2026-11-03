//! Selected whole bodies and source windows, with the body budget already charged.
use std::collections::{HashMap, HashSet};
use crate::tools::explore::session::ExploreLineRange;
#[derive(Default)]
pub(crate) struct AdaptiveBodies {
    pub ids: HashSet<String>,
    pub windows: HashMap<String, Vec<ExploreLineRange>>,
    pub chars: usize,
}
