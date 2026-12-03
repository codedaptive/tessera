//! `Default` for `SearchOptions`.

use super::search_options::SearchOptions;

impl Default for SearchOptions {
    /// The fork's defaults (`searchNodes`: `limit = 100, offset = 0`), every kind and language, no unknown kind, project settings or overlay ids.
    fn default() -> SearchOptions {
        SearchOptions {
            kinds: Vec::new(),
            unknown_kind: false,
            languages: Vec::new(),
            limit: 100,
            offset: 0,
            project_name_tokens: None,
            deprioritized: None,
            layer_node_ids: None,
        }
    }
}
