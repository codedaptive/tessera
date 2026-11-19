//! `tessera install` and `tessera uninstall`: place the binary and its links, wire the harnesses' skill and MCP
//! entry, record each placed item, and remove exactly those again.

mod choose_harnesses;
mod content_digest;
mod create_dirs;
mod detect_harnesses;
mod file_has_digest;
mod find_short_name_owner;
mod harness;
mod harness_from_id;
mod harness_id;
mod harness_mcp_path;
mod harness_skill_path;
mod install_command;
mod install_env;
mod install_env_from_process;
mod install_harness;
mod install_location;
mod install_manifest;
mod install_mode;
mod install_options;
mod is_link_to;
mod item_kind;
mod item_kind_name;
mod json_mcp_entry;
mod link_short_name;
mod load_manifest;
mod manifest_item;
mod manifest_item_new;
mod package_manager_prefix;
mod parse_install_args;
mod parse_uninstall_args;
mod pick_harnesses;
mod pick_mode;
mod place_binary;
mod place_link;
mod record_item;
mod recorded_item;
mod remove_item;
mod remove_mcp_entry;
mod save_manifest;
mod toml_mcp_entry;
mod uninstall_command;
mod uninstall_options;
mod wire_json_mcp;
mod wire_toml_mcp;
mod write_skill;
pub use install_command::install_command;
pub use install_env::InstallEnv;
pub use uninstall_command::uninstall_command;
#[cfg(test)]
mod content_digest_tests;
#[cfg(test)]
mod test_support;
#[cfg(test)]
mod parse_install_args_tests;
#[cfg(test)]
mod package_manager_prefix_tests;
#[cfg(test)]
mod file_has_digest_tests;
#[cfg(test)]
mod find_short_name_owner_tests;
#[cfg(test)]
mod detect_harnesses_tests;
#[cfg(test)]
mod pick_harnesses_tests;
#[cfg(test)]
mod pick_mode_tests;
#[cfg(test)]
mod install_command_tests;
#[cfg(test)]
mod uninstall_command_tests;
#[cfg(test)]
mod choose_harnesses_tests;
#[cfg(test)]
mod create_dirs_tests;
#[cfg(test)]
mod harness_from_id_tests;
#[cfg(test)]
mod harness_id_tests;
#[cfg(test)]
mod harness_mcp_path_tests;
#[cfg(test)]
mod harness_skill_path_tests;
#[cfg(test)]
mod install_env_from_process_tests;
#[cfg(test)]
mod install_harness_tests;
#[cfg(test)]
mod is_link_to_tests;
#[cfg(test)]
mod item_kind_name_tests;
#[cfg(test)]
mod link_short_name_tests;
#[cfg(test)]
mod load_manifest_tests;
#[cfg(test)]
mod manifest_item_new_tests;
#[cfg(test)]
mod parse_uninstall_args_tests;
#[cfg(test)]
mod place_binary_tests;
#[cfg(test)]
mod place_link_tests;
#[cfg(test)]
mod record_item_tests;
#[cfg(test)]
mod recorded_item_tests;
#[cfg(test)]
mod remove_item_tests;
#[cfg(test)]
mod remove_mcp_entry_tests;
#[cfg(test)]
mod save_manifest_tests;
#[cfg(test)]
mod wire_json_mcp_tests;
#[cfg(test)]
mod wire_toml_mcp_tests;
#[cfg(test)]
mod write_skill_tests;
