//! SwiftUI, UIKit and Vapor conventions.

mod closing_brace;
mod closure_call_names;
mod detect_swiftui;
mod detect_uikit;
mod detect_vapor;
mod enclosing_type;
mod extract_vapor;
mod named_handler;
mod one_owners_method;
mod owner_of;
mod resolve_swiftui;
mod resolve_uikit;
mod resolve_vapor;
mod resolve_vapor_handler;
mod swiftui_framework;
mod uikit_framework;
mod vapor_closure_routes;
mod vapor_framework;
mod vapor_group_prefixes;
mod vapor_handler_ref;
mod vapor_on_routes;
mod vapor_receiver_types;
mod vapor_route_arguments;
mod vapor_use_routes;
pub(super) use swiftui_framework::SwiftuiFramework;
pub(super) use uikit_framework::UikitFramework;
pub(super) use vapor_framework::VaporFramework;
#[cfg(test)]
mod closing_brace_tests;
#[cfg(test)]
mod closure_call_names_tests;
#[cfg(test)]
mod detect_swiftui_tests;
#[cfg(test)]
mod detect_uikit_tests;
#[cfg(test)]
mod detect_vapor_tests;
#[cfg(test)]
mod enclosing_type_tests;
#[cfg(test)]
mod extract_vapor_tests;
#[cfg(test)]
mod named_handler_tests;
#[cfg(test)]
mod one_owners_method_tests;
#[cfg(test)]
mod owner_of_tests;
#[cfg(test)]
mod resolve_swiftui_tests;
#[cfg(test)]
mod resolve_uikit_tests;
#[cfg(test)]
mod resolve_vapor_handler_tests;
#[cfg(test)]
mod resolve_vapor_tests;
#[cfg(test)]
mod swiftui_framework_tests;
#[cfg(test)]
mod uikit_framework_tests;
#[cfg(test)]
mod vapor_closure_routes_tests;
#[cfg(test)]
mod vapor_framework_tests;
#[cfg(test)]
mod vapor_group_prefixes_tests;
#[cfg(test)]
mod vapor_handler_ref_tests;
#[cfg(test)]
mod vapor_on_routes_tests;
#[cfg(test)]
mod vapor_receiver_types_tests;
#[cfg(test)]
mod vapor_route_arguments_tests;
#[cfg(test)]
mod vapor_use_routes_tests;
