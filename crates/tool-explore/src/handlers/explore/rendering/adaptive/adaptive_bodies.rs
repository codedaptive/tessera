//! Selected whole bodies and source windows, with the body budget already charged.
use crate::tools::explore::session::ExploreLineRange;
use std::collections::{HashMap, HashSet};
#[derive(Default)]
pub(crate) struct AdaptiveBodies {
    pub ids: HashSet<String>,
    pub windows: HashMap<String, Vec<ExploreLineRange>>,
    pub chars: usize,
}
