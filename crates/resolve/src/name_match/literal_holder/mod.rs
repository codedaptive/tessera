//! JavaScript object literals that own their members (fork name-matcher.ts:15633-15640, #2300): a named object
//! literal (`const App = {…}`, `App = {…}`, or one hung on a path, `window.App = {…}`, `App.utils = {…}`) makes each
//! function member a node qualified under its holder (`App::init`). A member is reached through its object, never
//! by its name alone (`is_object_member_reachable_by_name`). Also here: which nodes hold such a literal
//! (`is_object_literal_owner`), the path a holder is reached by (`holder_path`, `is_path_holder`), the literal a
//! function is a member of (`object_literal_owner_of`) and the one `this` means in a caller (`this_object_of`), and
//! the text and block readers they share (`holder_extent`, `JsBlockIndex`, `range_within`, `line_at`). A dotted call on a
//! holder's path reaches its member (`match_object_path_member`): by containment in the literal
//! (`resolve_object_literal_member`) or through the binding its property names (`resolve_object_literal_binding`),
//! on the nearest holder the call can see (`holder_scope_at`), the property read by `object_literal_property`.

mod destructures_member;
mod file_blocks;
mod has_parameter_binding;
mod holder_extent;
mod holder_path;
mod holder_scope_at;
mod host_global_prefixes;
mod is_object_literal_owner;
mod is_object_literal_language;
mod is_object_member_reachable_by_name;
mod is_path_holder;
mod js_block_index;
mod line_at;
mod match_object_path_member;
mod object_literal_owner_of;
mod object_literal_property;
mod range_within;
mod resolve_object_literal_binding;
mod resolve_object_literal_member;
mod this_object_of;
pub(crate) use host_global_prefixes::HOST_GLOBAL_PREFIXES;
pub(crate) use is_object_literal_owner::is_object_literal_owner;
pub(crate) use is_object_member_reachable_by_name::is_object_member_reachable_by_name;
pub(crate) use is_path_holder::is_path_holder;
pub(crate) use match_object_path_member::match_object_path_member;
pub(crate) use resolve_object_literal_binding::resolve_object_literal_binding;
pub(crate) use resolve_object_literal_member::resolve_object_literal_member;
#[cfg(test)]
mod destructures_member_tests;
#[cfg(test)]
mod file_blocks_tests;
#[cfg(test)]
mod has_parameter_binding_tests;
#[cfg(test)]
mod holder_extent_tests;
#[cfg(test)]
mod holder_path_tests;
#[cfg(test)]
mod holder_scope_at_tests;
#[cfg(test)]
mod is_object_literal_owner_tests;
#[cfg(test)]
mod is_object_literal_language_tests;
#[cfg(test)]
mod is_object_member_reachable_by_name_tests;
#[cfg(test)]
mod is_path_holder_tests;
#[cfg(test)]
mod js_block_index_tests;
#[cfg(test)]
mod line_at_tests;
#[cfg(test)]
mod match_object_path_member_tests;
#[cfg(test)]
mod object_literal_owner_of_tests;
#[cfg(test)]
mod object_literal_property_tests;
#[cfg(test)]
mod range_within_tests;
#[cfg(test)]
mod resolve_object_literal_binding_tests;
#[cfg(test)]
mod resolve_object_literal_member_tests;
#[cfg(test)]
mod this_object_of_tests;
