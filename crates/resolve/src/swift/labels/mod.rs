//! Swift argument labels (fork name-matcher `swiftArgumentLabels`, `swiftLabelsFit`, `swiftCallFitsLabels` and the
//! `cppParenListAfter` / `splitCppTopLevel` readers they use): a Swift overload is told apart by its labels as much as by
//! its argument count.

mod call_site_text;
mod paren_list_after;
mod retarget_swift_overload;
mod split_top_level;
mod swift_argument_labels;
mod swift_call_fits_labels;
mod swift_labels_fit;
pub(crate) use call_site_text::call_site_text;
pub(crate) use retarget_swift_overload::retarget_swift_overload;
pub(crate) use split_top_level::split_top_level;
pub(crate) use swift_call_fits_labels::swift_call_fits_labels;
#[cfg(test)]
mod call_site_text_tests;
#[cfg(test)]
mod paren_list_after_tests;
#[cfg(test)]
mod retarget_swift_overload_tests;
#[cfg(test)]
mod split_top_level_tests;
#[cfg(test)]
mod swift_argument_labels_tests;
#[cfg(test)]
mod swift_call_fits_labels_tests;
#[cfg(test)]
mod swift_labels_fit_tests;
