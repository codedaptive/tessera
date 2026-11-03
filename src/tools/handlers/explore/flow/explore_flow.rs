//! Named flow identity and its best bounded call chain for one query.
use std::collections::{HashMap, HashSet};
use crate::shared::Node;
use super::FlowStep;
#[derive(Default)]
pub(crate) struct ExploreFlow {
    pub tokens: Vec<String>, pub named: Vec<Node>, pub dynamic_named: Vec<Node>,
    pub families: Vec<(String, Vec<Node>)>, pub token_nodes: Vec<(String, Vec<String>)>,
    pub unique_ids: HashSet<String>, pub precise_ids: HashSet<String>,
    pub chain: Vec<FlowStep>, pub call_sites: HashMap<String, u32>,
}
