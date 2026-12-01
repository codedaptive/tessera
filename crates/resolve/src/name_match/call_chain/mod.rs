//! Chained calls, `inner().method`: the method of the type the inner call gives (fork `matchDottedCallChain` and
//! `lookupCalleeReturnType`).

mod constructs_via_bare_call;
mod lookup_callee_return_type;
mod match_dotted_call_chain;
mod match_go_dotted_call_chain;
mod match_scoped_call_chain;
mod split_chain_call;
pub(crate) use match_dotted_call_chain::match_dotted_call_chain;
pub(crate) use match_go_dotted_call_chain::match_go_dotted_call_chain;
pub(crate) use match_scoped_call_chain::match_scoped_call_chain;
#[cfg(test)]
mod constructs_via_bare_call_tests;
#[cfg(test)]
mod lookup_callee_return_type_tests;
#[cfg(test)]
mod match_dotted_call_chain_objc_tests;
#[cfg(test)]
mod match_dotted_call_chain_tests;
#[cfg(test)]
mod match_go_dotted_call_chain_tests;
#[cfg(test)]
mod match_scoped_call_chain_tests;
#[cfg(test)]
mod split_chain_call_tests;
