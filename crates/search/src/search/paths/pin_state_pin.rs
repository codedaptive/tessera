//! `PinState::pin`: taking a resolved token out of the query and pinning its files (query-paths.ts).

use super::pin_state::PinState;
use crate::tools::search::paths::QueryLineAnchor;

impl PinState<'_> {
    /// Consume token `i` and pin each of `matches` not pinned yet while the pin budget lasts. When the token named
    /// exactly one file and that file is pinned, it is remembered for prose line ranges and its own line reference
    /// `lines` becomes an anchor.
    pub(super) fn pin(&mut self, i: usize, matches: &[String], lines: Option<(u32, u32)>) {
        self.consumed.insert(i);
        for m in matches {
            if self.pinned_seen.contains(m) || self.pinned.len() >= self.max_pins {
                continue;
            }
            self.pinned_seen.insert(m.clone());
            self.pinned.push(m.clone());
        }
        if let [only] = matches {
            if self.pinned_seen.contains(only) {
                self.single_file_at.push((i, only.clone()));
                if let Some((start, end)) = lines {
                    self.anchors.push(QueryLineAnchor {
                        file: only.clone(),
                        start,
                        end,
                    });
                }
            }
        }
    }
}
