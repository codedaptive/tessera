//! Observe the caller's fractional limit without changing retrieval or integer diagnostic records.

use super::ExploreDiagnostics;
use serde_json::Number;

impl ExploreDiagnostics {
    /// Invalid observations are ignored: diagnostics cannot fail the actual explore call.
    pub fn set_max_files(&mut self, raw: f64) {
        if raw <= 0.0 {
            return;
        }
        let Some(number) = Number::from_f64(raw) else {
            return;
        };
        // Whole limits representable as u64 use integer JSON; fractional limits keep floating-point JSON.
        self.max_files = raw
            .to_string()
            .parse::<u64>()
            .map(Number::from)
            .unwrap_or(number);
    }
}
