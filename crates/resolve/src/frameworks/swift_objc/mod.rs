//! Swift ↔ Objective-C selector bridging and declaration exposure.

mod declaration_source_window;
mod detect_swift_objc;
mod is_objc_exposed;
mod objc_candidates;
mod resolve_objc_call_to_swift;
mod resolve_swift_call_to_objc;
mod resolve_swift_objc;
mod swift_base_names_for_objc_selector;
mod swift_objc_framework;

pub(super) use swift_objc_framework::SwiftObjcFramework;

#[cfg(test)]
mod declaration_source_window_tests;
#[cfg(test)]
mod detect_swift_objc_tests;
#[cfg(test)]
mod is_objc_exposed_tests;
#[cfg(test)]
mod objc_candidates_tests;
#[cfg(test)]
mod resolve_objc_call_to_swift_tests;
#[cfg(test)]
mod resolve_swift_call_to_objc_tests;
#[cfg(test)]
mod resolve_swift_objc_tests;
#[cfg(test)]
mod swift_base_names_for_objc_selector_tests;
#[cfg(test)]
mod swift_objc_framework_tests;
