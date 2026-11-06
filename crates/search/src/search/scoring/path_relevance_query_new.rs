//! `PathRelevanceQuery::new`: the fork's `pathRelevanceQuery` (query-utils.ts:239-292).

use std::collections::{HashMap, HashSet};

use crate::search::is_js_whitespace;
use crate::search::scoring::extract_search_terms;
use crate::search::scoring::normalize_name_token;
use crate::search::scoring::PathRelevanceQuery;

impl PathRelevanceQuery {
    /// Prepare `query` for path scoring.
    ///
    /// Words are whitespace-separated, in the original case. A word whose normalized form is a project-name token is
    /// dropped when other words remain (#720: the project name is context, not a discriminator). Each word counts
    /// once per path level through any of its sub-terms (`extract_search_terms` without stems: stems would inflate
    /// path scores), so `SuperBizAgent` is one concept, not four; words with the same sub-terms are grouped and
    /// counted.
    pub fn new(query: &str, project_name_tokens: Option<&HashSet<String>>) -> PathRelevanceQuery {
        let all_words: Vec<&str> = query
            .split(is_js_whitespace)
            .filter(|w| !w.is_empty())
            .collect();
        let kept: Vec<&str> = match project_name_tokens {
            Some(tokens) if !tokens.is_empty() => all_words
                .iter()
                .copied()
                .filter(|w| !tokens.contains(&normalize_name_token(w)))
                .collect(),
            _ => all_words.clone(),
        };
        let scored = if kept.is_empty() { &all_words } else { &kept };

        let mut words: Vec<(Vec<String>, i32)> = Vec::new();
        let mut index: HashMap<Vec<String>, usize> = HashMap::new();
        for word in scored {
            let subtokens = extract_search_terms(word, false);
            if subtokens.is_empty() {
                continue;
            }
            match index.get(&subtokens) {
                Some(&i) => words[i].1 += 1,
                None => {
                    index.insert(subtokens.clone(), words.len());
                    words.push((subtokens, 1));
                }
            }
        }
        let query_lower = query.to_lowercase();
        PathRelevanceQuery {
            empty: all_words.is_empty(),
            words,
            is_test_query: query_lower.contains("test") || query_lower.contains("spec"),
        }
    }
}
