//! Route tables split by app, and matching an href against them (fork frameworks/expo-router.ts:532-735 and
//! nextjs.ts:153-202), shared by the SvelteKit resolver and the SvelteKit synthesizers.

mod add_route_to;
mod app_root_for;
mod destinations_for_href;
mod href_destination;
mod insertion_map;
mod insertion_map_default;
mod insertion_map_get;
mod insertion_map_get_or_default;
mod insertion_map_insert;
mod insertion_map_is_empty;
mod insertion_map_iter;
mod insertion_map_values;
mod match_route;
mod rooted_route_table;
mod route_entry;
mod route_table;
mod routes_for_file;
pub(crate) use add_route_to::add_route_to;
pub(crate) use app_root_for::app_root_for;
pub(crate) use destinations_for_href::destinations_for_href;
pub(crate) use href_destination::HrefDestination;
use insertion_map::InsertionMap;
use match_route::match_route;
pub(crate) use rooted_route_table::RootedRouteTable;
use route_entry::RouteEntry;
pub(crate) use route_table::RouteTable;
pub(crate) use routes_for_file::routes_for_file;
#[cfg(test)]
mod add_route_to_tests;
#[cfg(test)]
mod app_root_for_tests;
#[cfg(test)]
mod destinations_for_href_tests;
#[cfg(test)]
mod href_destination_tests;
#[cfg(test)]
mod insertion_map_tests;
#[cfg(test)]
mod insertion_map_default_tests;
#[cfg(test)]
mod insertion_map_get_or_default_tests;
#[cfg(test)]
mod insertion_map_get_tests;
#[cfg(test)]
mod insertion_map_insert_tests;
#[cfg(test)]
mod insertion_map_is_empty_tests;
#[cfg(test)]
mod insertion_map_iter_tests;
#[cfg(test)]
mod insertion_map_values_tests;
#[cfg(test)]
mod match_route_tests;
#[cfg(test)]
mod rooted_route_table_tests;
#[cfg(test)]
mod route_entry_tests;
#[cfg(test)]
mod route_table_tests;
#[cfg(test)]
mod routes_for_file_tests;
#[cfg(test)]
mod test_support;
