//! The Express framework resolver (fork 4fdda779 src/resolution/frameworks/express.ts): Express-style route
//! registrations and the references from each route to its handler.

mod chain_routes;
mod express_framework;
mod express_route_node;
mod express_routes;
mod handler_arg;
mod handler_call_names;
mod handler_refs;
mod line_at;
mod reply_refs;
mod scan;
mod utf16_width;

pub(super) use express_framework::ExpressFramework;

#[cfg(test)]
mod chain_routes_tests;
#[cfg(test)]
mod express_framework_tests;
#[cfg(test)]
mod express_route_node_tests;
#[cfg(test)]
mod express_routes_tests;
#[cfg(test)]
mod handler_arg_tests;
#[cfg(test)]
mod handler_call_names_tests;
#[cfg(test)]
mod handler_refs_tests;
#[cfg(test)]
mod line_at_tests;
#[cfg(test)]
mod reply_refs_tests;
#[cfg(test)]
mod utf16_width_tests;
