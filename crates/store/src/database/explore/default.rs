//! `NameSubstringOptions::default`: the fork's unfiltered, prefix-inclusive scan with a 30-row limit.

use super::NameSubstringOptions;

impl Default for NameSubstringOptions {
    fn default() -> Self {
        Self {
            kinds: Vec::new(),
            languages: Vec::new(),
            limit: 30,
            exclude_prefix: false,
        }
    }
}
