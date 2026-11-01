//! `Default` for `SearchOptions`.

use super::search_options::SearchOptions;

impl Default for SearchOptions {
    /// The fork's defaults (`searchNodes`: `limit = 100, offset = 0`), every kind and language, no project settings.
    fn default() -> SearchOptions {
        SearchOptions {
            kinds: Vec::new(),
            languages: Vec::new(),
            limit: 100,
            offset: 0,
            project_name_tokens: None,
            deprioritized: None,
        }
    }
}
