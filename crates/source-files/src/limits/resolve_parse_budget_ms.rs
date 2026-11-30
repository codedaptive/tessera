//! `resolve_parse_budget_ms`: how long indexing gives the parse of one file.

/// Keeps the default large-file budget bounded; the parse pool's hard-kill window is three times this.
const MAX_SCALED_PARSE_TIMEOUT_MS: u32 = 20_000;

/// The fork's `resolveParseBudgetMs` (`src/extraction/parse-budget.ts`): the per-file soft timeout, `base_ms` plus
/// ten seconds for each whole 100,000 of `content_length`, capped at 20 seconds or `base_ms` if that is larger. Size
/// scaling helps legitimate large sources, but an uncapped linear budget gave data-only headers near the 1 MiB file
/// limit a 4.5 to 5 minute hard-kill window; an explicit larger base is still respected for slow storage.
pub fn resolve_parse_budget_ms(base_ms: u32, content_length: usize) -> u32 {
    let steps = u32::try_from(content_length / 100_000).unwrap_or(u32::MAX);
    let scaled = base_ms.saturating_add(steps.saturating_mul(10_000));
    scaled.min(base_ms.max(MAX_SCALED_PARSE_TIMEOUT_MS))
}
