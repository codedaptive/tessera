//! The Spring framework resolver (fork 4fdda779 src/resolution/frameworks/java.ts:12-761): Spring Boot routes, config
//! keys and `@Value` / `@ConfigurationProperties` bindings, and its dependency-injection name conventions.

mod annotated_method_name;
mod annotation;
mod canonical_config_key;
mod detect_spring;
mod extract_spring;
mod is_spring_config_file;
mod join_path;
mod line_at;
mod parse_mapping_paths;
mod read_annotation;
mod read_identifier;
mod resolve_config_key;
mod resolve_config_prefix;
mod resolve_spring;
mod resolve_spring_convention;
mod route_handler_at;
mod skip_group;
mod spring_config_constants;
mod spring_config_nodes;
mod spring_framework;
mod spring_node;
mod spring_route_nodes;
mod spring_value_bindings;
mod utf16_len;

pub(super) use spring_framework::SpringFramework;

#[cfg(test)]
mod annotated_method_name_tests;
#[cfg(test)]
mod canonical_config_key_tests;
#[cfg(test)]
mod extract_spring_tests;
#[cfg(test)]
mod is_spring_config_file_tests;
#[cfg(test)]
mod join_path_tests;
#[cfg(test)]
mod resolve_spring_tests;
#[cfg(test)]
mod skip_group_tests;
#[cfg(test)]
mod spring_config_nodes_tests;
#[cfg(test)]
mod spring_framework_tests;
