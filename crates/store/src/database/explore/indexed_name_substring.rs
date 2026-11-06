//! `indexed_name_substring`: S-16 reader-only revision cache, including unsupported-name states.

use super::build_name_substring_index::build_name_substring_index;
use super::name_substring_kinds::NAME_SUBSTRING_KINDS;
use super::name_substring_scan_order::name_substring_scan_order;
use super::search_name_substring::search_name_substring;
use super::{NameSubstringMatch, NameSubstringOptions};
use crate::Store;
use crate::StoreError;
use std::collections::HashMap;

/// None asks the unchanged SQL path. Writers never build or retain an index, including in transactions.
pub(super) fn indexed_name_substring(
    store: &Store,
    substring: &str,
    options: &NameSubstringOptions,
) -> Result<Option<Vec<NameSubstringMatch>>, StoreError> {
    let kinds: Vec<_> = options.kinds.iter().map(ToString::to_string).collect();
    if store.writable || kinds.is_empty() || !options.languages.is_empty()
        // SQLite LIKE decodes U+FFFE/U+FFFF as U+FFFD; literal Rust matching would disagree.
        || substring.is_empty() || substring.contains(['%', '\0', '\u{fffe}', '\u{ffff}'])
        // SQLite's default LIKE ceiling is 50,000 bytes; the scan adds two '%' bytes. The 30,000-kind
        // guard leaves parameter headroom, as the store's chunked reads do. Size errors stay with SQL.
        || substring.len() > 49_998 || kinds.len() > 30_000
        || kinds.iter().any(|k| !NAME_SUBSTRING_KINDS.contains(&k.as_str()))
    {
        return Ok(None);
    }
    let mut memo = store
        .name_substring_memo
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    loop {
        let revision = store.revision()?;
        if !matches!(&*memo, Some((stamp, _)) if *stamp == revision) {
            *memo = None;
            let built = build_name_substring_index(store);
            if store.revision()? != revision {
                continue;
            }
            *memo = Some((revision, built?));
        }
        let answer = (|| {
            let Some((_, Some(index))) = &mut *memo else {
                return Ok(None);
            };
            let Some(order) = name_substring_scan_order(store, index, &kinds)? else {
                return Ok(None);
            };
            let Some(ids) = search_name_substring(index, substring, &kinds, options, order) else {
                return Ok(None);
            };
            let refs: Vec<_> = ids.iter().map(String::as_str).collect();
            let mut nodes: HashMap<_, _> = store
                .nodes_by_ids(&refs)?
                .into_iter()
                .map(|n| (n.id.clone(), n))
                .collect();
            Ok(Some(
                ids.into_iter()
                    .filter_map(|id| nodes.remove(&id))
                    .map(|node| NameSubstringMatch { node, score: 1.0 })
                    .collect(),
            ))
        })();
        // Build, scan-order calibration and hit rehydration are separate reads. Neither mixed-commit nodes nor
        // errors from an intervening state may escape or enter the memo: retry the complete read after a commit.
        if store.revision()? == revision {
            return answer;
        }
        *memo = None;
    }
}
