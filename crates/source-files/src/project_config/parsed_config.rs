//! The validated snapshot shared by every project configuration loader.

use std::collections::HashMap;

use crate::shared::Language;

#[derive(Clone, Debug, Default, PartialEq)]
pub(super) struct ParsedConfig {
    pub extensions: HashMap<String, Language>,
    pub include_ignored: Vec<String>,
    pub exclude: Vec<String>,
    pub include: Vec<String>,
    pub deprioritize: Vec<String>,
}
