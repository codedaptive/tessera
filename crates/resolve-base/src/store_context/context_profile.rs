//! `ContextProfile`: what a `StoreContext` was asked and what it read to answer.

use std::collections::BTreeMap;

use super::ReadCounts;

/// The counts a `StoreContext` keeps of its own work, from `StoreContext::profile`: the time a run spends in the
/// context, split by what the resolvers asked and by what the context read to answer, so a profile can say where a
/// resolution's time goes and how often a memo answered. A method called inside another adds its call but no time,
/// so the methods' nanos sum to the time in the context, each nanosecond once.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ContextProfile {
    /// Per `ResolutionContext` method (`get_nodes_by_name`, ...): calls, memo hits, and time when called from
    /// outside the context's methods.
    pub methods: BTreeMap<&'static str, ReadCounts>,
    /// Per store read (`nodes_by_name`, `edges_out`, ...) and disk read (`disk:read_file`, ...) behind the methods:
    /// calls and time.
    pub reads: BTreeMap<&'static str, ReadCounts>,
}
