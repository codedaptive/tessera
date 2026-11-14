//! `JsNameSites`: what `js_name_sites` answers (4fdda779 name-matcher.ts:13761). Named `js_name_sites_type.rs`
//! because `js_name_sites.rs` holds the function of the same name.

/// Which of `js_code_binds_name`'s two patterns a mention of the name could match.
#[derive(Debug, PartialEq)]
pub(super) struct JsNameSites {
    pub(super) declaration: bool,
    pub(super) parameter: bool,
}
